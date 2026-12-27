// codechi:test zut
use super::{run_detekt, DETEKT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_detekt_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join("detekt.yml");
    let repo = fake_copy(&["Demo.kt"]);
    let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "").with_file(&config, "")
        .with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
        let got = run_detekt(&DETEKT, &rule, folder, &crate::host::Host { run: &run, on_path: &|_| true, ..*host });
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()
        ) }));
        assert!(!ran.get());
    });
}

#[test]
fn run_detekt_config_layers() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Demo.kt"]);
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "detekt.exe" } else { "detekt" };
    for (config, expected) in [(None, "detekt.yml"), (Some("custom.yml"), "custom.yml")] {
        let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "").with_file(folder.join("detekt.yml"), "")
            .with_file(folder.join("custom.yml"), "");
        let processes = FakeProcesses::new().with_program(folder.join(program), move |cmd| {
            let args = cmd.args.windows(2).find(|pair| pair[0] == "--config").unwrap();
            let (first, layer) = args[1].to_str().unwrap().split_once(',').unwrap();
            assert_eq!(Path::new(first), folder.join(expected));
            assert!(!layer.is_empty());
            Ok(Output { code: Some(1), stdout: vec![], stderr: vec![] })
        });
        let mut rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
        rule.config = config.map(String::from);
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_detekt(&DETEKT, &rule, folder, host);
            assert!(host.raw_chars.get().is_some(), "{expected}: {result:?}");
        });
    }
}

#[test]
fn run_detekt_batches_reports_and_counts_without_console() {
    use crate::host::Host;
    use ports::{Cmd, Files};
    use rules::RelPath;
    use std::cell::{Cell, RefCell};

    let label = "two 17,000-character Kotlin stems exceed 32,767 together";
    let names = ["a", "b"].map(|prefix| format!("{prefix}{}.kt", "a".repeat(17_000)));
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(folder.join(&names[0]), "").with_file(folder.join(&names[1]), "");
    let reports = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let i = reports.borrow().len();
        let input = cmd.args.windows(2).find(|pair| pair[0] == "--input").unwrap();
        assert_eq!(input[1].to_string_lossy(), format!("./{}", names[i]), "{label}");
        let pair = cmd.args.windows(2).find(|pair| pair[0] == "--report").unwrap();
        let path = Path::new(pair[1].to_str().unwrap().strip_prefix("sarif:").unwrap());
        reports.borrow_mut().push(path.to_owned());
        let report = serde_json::json!({"runs":[{"results":[{"ruleId":"detekt.style.MagicNumber",
            "locations":[{"physicalLocation":{"artifactLocation":{"uri":names[i]}}}]}]}]}).to_string();
        if files.read_info(path).is_ok() {
            files.append(path, report.as_bytes()).unwrap();
        } else {
            files.write_new_file(path.parent().unwrap(), path.file_name().unwrap().to_str().unwrap(), report.as_bytes(), None).unwrap();
        }
        Ok(Output { code: Some(2), stdout: b"console\n".to_vec(), stderr: b"warn\n".to_vec() })
    };
    let host = Host {
        ports: EnginePorts { repo: &repo, files: &files, ..fake_ports() },
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Cell::new(vec![]), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
    let hits = run_detekt(&DETEKT, &rule, folder, &host).expect(label);
    let paths = reports.borrow().clone();
    assert_eq!(paths.len(), 2, "{label}");
    assert_ne!(paths[0], paths[1], "{label}");
    assert_eq!(paths[0].as_os_str().len(), paths[1].as_os_str().len(), "{label}");
    assert_eq!(hits.into_iter().map(|hit| hit.path).collect::<Vec<_>>(), names.each_ref().map(|name| RelPath::new(name)), "{label}");
    assert_eq!(host.raw_chars.get(), Some(34_226), "two 17,108-character results plus two 5-character warnings");
}

#[test]
fn run_detekt_temp_failures() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Demo.kt"]);
    let rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
    for (op, token) in [(FilesOp::MakeTempFile, "config layer"), (FilesOp::MakeTempDir, "report file"), (FilesOp::WriteNewFile, "report file")] {
        let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "")
            .with_failing_call(op, 1, FileError::Other("full".into()));
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_detekt(&DETEKT, &rule, folder, host);
            assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
                if stderr.contains(token) && stderr.contains("full")), "{token}: {result:?}");
        });
    }
}

#[test]
fn run_detekt_nested_config_with_comma_is_rejected() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["Demo.kt"]);
    let files = FakeFiles::new().with_file(folder.join("Demo.kt"), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let mut rule = Rule::new("magic", Engine::Detekt, "MagicNumber");
    rule.config = Some("a/b/own,extra.yml".into());
    let expected = if cfg!(windows) {
        r"cannot give detekt the path C:/work\a\b\own,extra.yml: detekt splits its paths on `,` and `;`"
    } else {
        "cannot give detekt the path /work/a/b/own,extra.yml: detekt splits its paths on `,` and `;`"
    };
    check_host(ports, None, |host| {
        assert_eq!(run_detekt(&DETEKT, &rule, folder, host), Err(Stop::Failed { code: None, stderr: expected.into() }));
    });
}
