// codechi:test zit
use super::super::import_failure::ImportFailure;
use super::super::import_plan::ImportPlan;
use super::super::read_imports::read_imports;
use super::super::write_import::write_import;
use super::import_restore_tests::Fixture;
use crate::ruff_import::settings::{ImportRules, RuleFileEdit};
use ports::{FileError, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::fs;

#[test]
fn blocked_record_reports_config_removal_failure() {
    let f = Fixture::new();
    let record = f.record();
    let folder = record.parent().unwrap();
    fs::create_dir_all(folder.parent().unwrap()).unwrap();
    fs::write(folder, "blocked").unwrap();
    let config = f.project.join("tao-ruff.toml");
    let plan = ImportPlan {
        rules: f.project.join("tao.toml"), top: f.project.clone(), original: "version = 1\n# original\n".into(),
        edit: RuleFileEdit { text: "version = 1\n".into(), added: vec![] }, planned: ImportRules::default(),
        settings: f.project.join("ruff.toml"), old: f.project.join("ruff.toml.old"), cut: None,
        tao_ruff: Some((config.clone(), "line-length = 99\n".into())),
    };
    let files = FakeFiles::new().with_file(&plan.rules, &plan.original)
        .with_failing_call(FilesOp::RemoveTempFile, 1, FileError::Other("denied".into()));
    let Err(ImportFailure::Failed(why)) = write_import(&files, &plan, &f.home, 0) else { panic!("blocked record") };
    assert!(why.contains("imports.jsonl"), "{why}");
    assert!(why.contains(&format!("; removing {} failed", config.display())), "{why}");
    assert_eq!(files.read_text(&plan.rules).unwrap(), "version = 1\n# original\n");
    assert_eq!(files.read_text(&config).unwrap(), "line-length = 99\n");
}

#[test]
fn failed_move_and_close_names_record() {
    let f = Fixture::new();
    let record = f.record();
    let plan = ImportPlan {
        rules: f.project.join("tao.toml"), top: f.project.clone(), original: "version = 1\n# original\n".into(),
        edit: RuleFileEdit { text: "version = 1\n".into(), added: vec![] }, planned: ImportRules::default(),
        settings: f.project.join("ruff.toml"), old: f.project.join("ruff.toml.old"), cut: None, tao_ruff: None,
    };
    let files = FakeFiles::new().with_file(&plan.rules, &plan.original)
        .with_folder(record.parent().unwrap())
        .with_failing_call(FilesOp::Append, 2, FileError::Other("injected".into()));
    let Err(ImportFailure::Failed(why)) = write_import(&files, &plan, &f.home, 0) else { panic!("expected failure") };
    assert_eq!(files.read_text(&plan.rules).unwrap(), plan.original);
    assert!(why.contains(&format!("; closing its line in {}", record.display())), "{why}");
}

#[test]
fn conditions_initial_rule_errors() {
    for case in ["missing", "directory"] {
        let f = Fixture::new();
        let rules = f.project.join("tao.toml");
        fs::remove_file(&rules).unwrap();
        if case == "directory" { fs::create_dir(&rules).unwrap(); }
        f.write("ruff.toml", "keep");
        let plan = ImportPlan {
            rules: rules.clone(), top: f.project.clone(), original: String::new(),
            edit: RuleFileEdit { text: "version = 1\n".into(), added: vec![] }, planned: ImportRules::default(),
            settings: f.project.join("ruff.toml"), old: f.project.join("ruff.toml.old"), cut: None, tao_ruff: None,
        };
        let Err(ImportFailure::Failed(why)) = write_import(&host::Disk, &plan, &f.home, 0) else { panic!("{case}") };
        assert!(why.contains("tao.toml"), "{case}: {why}");
        assert_eq!(rules.exists(), case == "directory", "{case}");
        assert_eq!(fs::read(&plan.settings).unwrap(), b"keep");
        assert!(!f.record().exists());
    }
}

#[test]
fn failed_import_undoes_only_its_own_writes() {
    for case in ["invalid edit", "occupied config", "blocked record", "missing settings"] {
        let f = Fixture::new();
        let rules = f.project.join("tao.toml");
        let config = f.project.join("tao-ruff.toml");
        let text = match case {
            "invalid edit" => "version = 2\n",
            "occupied config" => {
                fs::write(&config, b"keep").unwrap();
                "version = 1\n"
            }
            "blocked record" => {
                fs::create_dir_all(f.record()).unwrap();
                "version = 1\n"
            }
            _ => "version = 1\n",
        };
        let plan = ImportPlan {
            rules: rules.clone(), top: f.project.clone(), original: fs::read_to_string(&rules).unwrap(),
            edit: RuleFileEdit { text: text.into(), added: vec![] }, planned: ImportRules::default(),
            settings: f.project.join("ruff.toml"), old: f.project.join("ruff.toml.old"), cut: None,
            tao_ruff: Some((config.clone(), "line-length = 99\n".into())),
        };
        match write_import(&host::Disk, &plan, &f.home, 0) {
            Err(ImportFailure::Problems(problems)) if case == "invalid edit" => {
                assert!(problems.iter().any(|p| p.what.contains("version") && p.what.contains("not 2")), "{problems:?}");
            }
            Err(ImportFailure::Failed(why)) => {
                let token = match case {
                    "occupied config" => "tao-ruff.toml",
                    "blocked record" => "imports.jsonl",
                    "missing settings" => "ruff.toml.old",
                    _ => panic!("{case}: {why}"),
                };
                assert!(why.contains(token), "{case}: {why}");
            }
            _ => panic!("{case}"),
        }
        assert_eq!(fs::read(&rules).unwrap(), b"version = 1\n# keep this comment\n", "{case}");
        assert_eq!(config.exists(), case == "occupied config", "{case}");
        if case == "occupied config" { assert_eq!(fs::read(config).unwrap(), b"keep"); }
        if case == "missing settings" {
            assert_eq!(fs::read_to_string(f.record()).unwrap().lines().count(), 2);
            assert!(read_imports(&f.home).unwrap().is_empty());
        }
    }
}
