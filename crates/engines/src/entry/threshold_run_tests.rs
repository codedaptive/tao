// codechi:test zut

use super::entry_cmd_tests::fake_entry;
use super::{threshold_run, Entry, Params, Pick, Reach, Threshold};
use crate::fake_ports::fake_ports;
use rules::{Rule, RuleFile};
use std::ffi::OsString;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";
static COMPLEXITY: [Threshold; 1] =
    [Threshold { name: "max_complexity", check: "C901", max: 50, setting: |n| format!("lint.max-complexity={n}") }];

fn limited(reach: Reach, config: Option<&'static str>) -> Entry {
    let params = Params::Thresholds { args: &[], thresholds: &COMPLEXITY, reach };
    fake_entry(Pick::Arg("--select="), params, config)
}

fn rule(check: &str, extra: &str) -> Rule {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"{check}\"\nfix = \"f\"\n{extra}");
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[test]
fn an_arg_reach_gives_the_rules_config_then_the_threshold() {
    let rule = rule("C901", "config = \"lint.toml\"\nparams = { max_complexity = 12 }\n");
    let run = threshold_run(&limited(Reach::Arg("--config="), Some("--config=")), &rule, Path::new(FOLDER), fake_ports().files);
    let run = run.unwrap().unwrap();
    assert_eq!(run.args, os(&["--config=lint.toml", "--config=lint.max-complexity=12"]));
    assert!(run.env.is_empty(), "{:?}", run.env);
}

#[test]
fn no_config_argument_when_the_rule_or_the_entry_gives_none() {
    let entry = limited(Reach::Arg("--set="), Some("--config="));
    let run = threshold_run(&entry, &rule("C901", "params = { max_complexity = 3 }\n"), Path::new(FOLDER), fake_ports().files);
    assert_eq!(run.unwrap().unwrap().args, os(&["--set=lint.max-complexity=3"]));
    let entry = limited(Reach::Arg("--set="), None);
    let rule = rule("C901", "config = \"lint.toml\"\nparams = { max_complexity = 3 }\n");
    let run = threshold_run(&entry, &rule, Path::new(FOLDER), fake_ports().files);
    assert_eq!(run.unwrap().unwrap().args, os(&["--set=lint.max-complexity=3"]));
}

#[test]
fn a_refused_threshold_is_the_param_why() {
    use ports::{DirEntry, FileKind, Files};
    for reach in [
        Reach::Arg("--config="),
        Reach::File { option: "--config=", ext: "yml", own: None },
        Reach::Dir { env: "LINT_DIR", file: "lint.toml" },
    ] {
        let entry = limited(reach, Some("--config="));
        for (check, params, why) in [
            ("C901", "params = { max_complexity = 0 }\n", "lint param max_complexity: must be a whole number from 1 to 50"),
            ("E711", "params = { max_complexity = 5 }\n", "lint param max_complexity: read only with check `C901`"),
        ] {
            let files = ports_fakes::FakeFiles::new();
            let got = threshold_run(&entry, &rule(check, params), Path::new(FOLDER), &files);
            assert_eq!(got.err().as_deref(), Some(why), "{reach:?} {check}");
            let probe = files.make_temp_dir("probe").unwrap();
            assert_eq!(
                files.list(probe.parent().unwrap()).unwrap(),
                [DirEntry { name: probe.file_name().unwrap().into(), kind: FileKind::Folder }],
                "{reach:?} {check}"
            );
        }
    }
}

#[test]
fn threshold_run_failed_look() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let own = folder.join(".swiftlint.yml");
    let entry = limited(Reach::File { option: "--config=", ext: "yml", own: Some(".swiftlint.yml") }, Some("--config="));
    let files = ports_fakes::FakeFiles::new().with_file(&own, "")
        .with_failing_call(ports_fakes::FilesOp::ReadInfo, 1, ports::FileError::Other("permission denied".into()));
    let got = threshold_run(&entry, &rule("C901", "params = { max_complexity = 3 }"), folder, &files);
    assert_eq!(got.err(), Some(format!(
        "{}: cctao cannot read it: permission denied; exceptions go in the rule file", own.display()
    )));
}

#[test]
fn a_file_threshold_uses_the_local_config_only_without_an_explicit_one() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let own = folder.join("local.yml");
    let entry = limited(Reach::File { option: "--config=", ext: "yml", own: Some("local.yml") }, Some("--config="));
    for (files, config, first) in [
        (ports_fakes::FakeFiles::new().with_file(&own, ""), "", Some(format!("--config={}", own.display()))),
        (ports_fakes::FakeFiles::new().with_file(&own, ""), "config = 'explicit.yml'", Some("--config=explicit.yml".into())),
        (ports_fakes::FakeFiles::new().with_folder(&own), "", None),
        (ports_fakes::FakeFiles::new(), "", None),
    ] {
        let rule = rule("C901", &format!("params = {{ max_complexity = 3 }}\n{config}"));
        let run = threshold_run(&entry, &rule, folder, &files).unwrap().unwrap();
        assert_eq!(run.args.len(), 1 + usize::from(first.is_some()), "{config}");
        if let Some(first) = first {
            assert_eq!(run.args[0], OsString::from(first));
        }
        let path = run.args.last().unwrap().to_str().unwrap().strip_prefix("--config=").unwrap();
        assert_eq!(ports::Files::read_text(&files, Path::new(path)).as_deref(), Ok("lint.max-complexity=3"));
    }
}

#[test]
fn threshold_write_failures_name_the_engine() {
    use ports_fakes::{FakeFiles, FilesOp};
    let rule = rule("C901", "params = { max_complexity = 3 }");
    for (op, reach) in [
        (FilesOp::MakeTempFile, Reach::File { option: "--config=", ext: "yml", own: None }),
        (FilesOp::MakeTempDir, Reach::Dir { env: "LINT_DIR", file: "lint.toml" }),
        (FilesOp::WriteNewFile, Reach::Dir { env: "LINT_DIR", file: "lint.toml" }),
    ] {
        let files = FakeFiles::new().with_failing_call(op, 1, ports::FileError::Other("disk full".into()));
        let result = threshold_run(&limited(reach, None), &rule, Path::new(FOLDER), &files);
        assert_eq!(result.err().as_deref(), Some("cannot write the lint threshold config: disk full"), "{op:?}");
    }
}

#[test]
fn no_threshold_given_is_none() {
    let entry = limited(Reach::Arg("--config="), Some("--config="));
    let got = threshold_run(&entry, &rule("C901", "config = \"lint.toml\"\n"), Path::new(FOLDER), fake_ports().files);
    assert!(got.unwrap().is_none());
}

#[test]
fn an_entry_without_thresholds_is_none() {
    let entry = fake_entry(Pick::Arg("--select="), Params::Args(&[]), Some("--config="));
    let got = threshold_run(&entry, &rule("C901", "params = { max_complexity = 5 }\n"), Path::new(FOLDER), fake_ports().files);
    assert!(got.unwrap().is_none());
}
