// codechi:test zit

use super::{run_pmd_with, PMD};
use crate::host::Host;
use crate::types::{Hit, Stop};
use ports_fakes::{FakeFiles, FilesOp};
use procio::{Cmd, Output};
use rules::{RelPath, RuleFile, NO_FILE_UNDER_PATHS_WHY};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const DIR: &str = "/private/tmp/tm-pmd-capture/data/viol";
const FIXED: [&str; 6] = [
    "check",
    "--no-cache",
    "--no-progress",
    "--format=sarif",
    "--suppress-marker=TM-NOPMD-OFF",
    "--rulesets=category/java/bestpractices.xml/UnusedPrivateField",
];

#[test]
fn run_pmd_with_hands_pmd_the_files_the_rule_applies_to() {
    let hit = Hit { path: RelPath::new("Foo.java"), line: Some(2), col: Some(17), what: "Avoid unused private fields such as 'unused'.".to_string() };
    let failed = Stop::Failed { code: None, stderr: "not a working copy".into() };
    let no_files = Stop::NoFiles { why: "no file its engine checks".into() };
    let comma = Stop::Failed {
        code: None,
        stderr: "a,b/Foo.java: pmd reads ',' in --file-list as a separator, so cctao cannot hand it this file".into(),
    };
    let under = Stop::NoFiles { why: NO_FILE_UNDER_PATHS_WHY.into() };
    let rows: [(&str, Result<Vec<&str>, Stop>, &[&str], bool, Result<Vec<Hit>, Stop>, Option<&str>); 8] = [
        ("file list write fails", Ok(vec!["Foo.java"]), &[], true, Err(Stop::Failed {
            code: None, stderr: "cannot write PMD's file list: write denied".into(),
        }), None),
        ("one file applies", Ok(vec!["lib/Bar.java", "Foo.java"]), &[], false, Ok(vec![hit.clone()]), Some("Foo.java\n")),
        ("two files apply", Ok(vec!["Foo.java", "src/Foo.java"]), &[], false, Ok(vec![hit.clone()]), Some("Foo.java\nsrc/Foo.java\n")),
        ("paths given: the files under them", Ok(vec!["Foo.java", "src/Foo.java", "srcx/Foo.java"]), &["src"], false, Ok(vec![hit]), Some("src/Foo.java\n")),
        ("paths given: no file under them", Ok(vec!["Foo.java", "lib/Bar.java"]), &["src"], false, Err(under), None),
        ("none applies", Ok(vec!["lib/Bar.java"]), &[], false, Err(no_files), None),
        ("a kept path holds a comma", Ok(vec!["Foo.java", "a,b/Foo.java", "c,d/Foo.java"]), &[], false, Err(comma), None),
        ("the listing fails", Err(failed.clone()), &[], false, Err(failed), None),
    ];
    let mut failures = Vec::new();
    for (name, listed, only, fail_write, want, list) in rows {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        let text = "version = 1\n[[rule]]\nid = \"f\"\nengine = \"pmd\"\ncheck = \"category/java/bestpractices.xml/UnusedPrivateField\"\nfix = \"f\"\npaths = [\"**/Foo.java\"]\n";
        let file = RuleFile::parse(text, Path::new(DIR)).unwrap();
        let seen = RefCell::new(None);
        let files = if fail_write {
            FakeFiles::new().with_failing_call(FilesOp::MakeTempFile, 1, ports::FileError::Other("write denied".into()))
        } else {
            FakeFiles::new()
        };
        let ports = crate::EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
        let run = |cmd: &Cmd| {
            let (fixed, last) = cmd.args.split_at(cmd.args.len() - 1);
            assert_eq!(fixed, FIXED.map(OsString::from), "{name}");
            let path = PathBuf::from(last[0].to_str().unwrap().strip_prefix("--file-list=").unwrap());
            *seen.borrow_mut() = Some((ports.files.read_text(&path).unwrap(), path, cmd.env_remove.clone()));
            Ok(Output { code: Some(4), stdout: include_bytes!("fixtures/violation.sarif").to_vec(), stderr: Vec::new() })
        };
        let on_path = |_: &str| -> bool { panic!("run_pmd_with looks nothing up on PATH") };
        let host = Host {
            ports, run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &only, settings: &[],
        };
        let lister = |folder: &Path| {
            assert_eq!(folder, Path::new(DIR), "{name}");
            listed.clone().map(|files| files.into_iter().map(PathBuf::from).collect())
        };
        let got = run_pmd_with(&lister, &PMD, &file.rules[0], Path::new(DIR), &host);
        if got != want {
            failures.push(format!("{name}: got {got:?}, wanted {want:?}"));
        }
        match (seen.into_inner(), list) {
            (Some((lines, path, removed)), Some(list)) => {
                assert_eq!(lines, list, "{name}");
                assert_eq!(removed, [OsString::from("CLASSPATH")], "{name}");
                assert_eq!(ports.files.read_text(&path), Err(::ports::FileError::NotFound), "{name}: the file list outlived the run");
            }
            (None, None) => {}
            (ran, _) => failures.push(format!("{name}: ran {ran:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
