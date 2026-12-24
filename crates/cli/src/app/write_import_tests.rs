// codechi:test zut
use super::import_failure::ImportFailure;
use super::import_plan::ImportPlan;
use super::write_import::write_import;
use crate::ruff_import::settings::{ImportRules, RuleFileEdit};
use ports::{FileError, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn write_import_rows() {
    let top = Path::new(if cfg!(windows) { r"C:\p" } else { "/p" });
    let rules = top.join("tao.toml");
    let config = top.join("tao-ruff.toml");
    for (case, text, failures, named, token) in [
        ("rollback fails", "version = 2\n", &[2][..], &rules, "does not read back"),
        (
            "put back fails after config write fails",
            "version = 1\n",
            &[2, 3][..],
            &config,
            "; putting the rule file back failed",
        ),
    ] {
        let plan = ImportPlan {
            rules: rules.clone(), top: top.into(), original: "version = 1\n# original\n".into(),
            edit: RuleFileEdit { text: text.into(), added: vec![] }, planned: ImportRules::default(),
            settings: top.join("ruff.toml"), old: top.join("ruff.toml.old"), cut: None,
            tao_ruff: Some((config.clone(), "line-length = 99\n".into())),
        };
        let mut files = FakeFiles::new().with_file(&rules, &plan.original);
        for &call in failures {
            files = files.with_failing_call(FilesOp::WriteNewFile, call, FileError::Other("denied".into()));
        }
        let Err(ImportFailure::Failed(why)) = write_import(&files, &plan, Path::new("unused"), 0) else {
            panic!("{case}");
        };
        assert!(why.contains(&named.display().to_string()), "{case}: {why}");
        assert!(why.contains(token), "{case}: {why}");
        assert_eq!(files.read_text(&rules).unwrap(), text, "{case}");
        assert_eq!(files.list(top).unwrap().len(), 1, "{case}");
    }
}
