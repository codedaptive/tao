// codechi:test zit
use crate::host::Host;
use crate::run_rules_counted_with::run_rules_counted_with;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RuleFile, RuleOutcome};
use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};

#[path = "../../../tests/support/git.rs"]
mod git_support;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-clippy-exclude-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn clippy_exclude_all_with_an_unlistable_folder() {
    let rules = [
        ("tm-rust-dead-code", "dead_code"),
        ("tm-rust-unused-imports", "unused_imports"),
        ("tm-rust-unused-variables", "unused_variables"),
        ("tm-rust-deprecated", "deprecated"),
        ("tm-rust-allow-without-reason", "clippy::allow_attributes_without_reason"),
        ("tm-rust-nesting", "clippy::excessive_nesting"),
        ("tm-rust-dbg", "clippy::dbg_macro"),
    ];
    let rows: [(&str, &[&str]); 2] = [
        ("all seven excluded", &[
            "tm-rust-dead-code", "tm-rust-unused-imports", "tm-rust-unused-variables", "tm-rust-deprecated",
            "tm-rust-allow-without-reason", "tm-rust-nesting", "tm-rust-dbg",
        ]),
        ("three excluded", &["tm-rust-dead-code", "tm-rust-deprecated", "tm-rust-dbg"]),
    ];
    let mut failed = Vec::new();
    for (case, excluded) in rows {
        let result = std::panic::catch_unwind(|| {
            let dir = TempDir::new(case);
            git_support::git(&dir.0, &["init", "-q"], b"");
            fs::create_dir(dir.0.join("src")).unwrap();
            fs::write(dir.0.join("Cargo.toml"), "[package]\nname = \"broken\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
            fs::write(dir.0.join("src/lib.rs"), "pub fn f() -> u32 { \"x\" }\n").unwrap();
            fs::write(dir.0.join(".git/index"), "broken").unwrap();
            assert_eq!(crate::files_in_folder::files_in_folder(&dir.0), None, "{case}: trigger");

            let mut text = String::from("version = 1\nbaseline = [\"standard@2\"]\n");
            for id in excluded {
                text.push_str(&format!("[[override]]\nrule = \"{id}\"\nexclude = [\"**\"]\n"));
            }
            let file = RuleFile::parse(&text, Path::new(".")).unwrap();
            let commands = RefCell::new(Vec::<Cmd>::new());
            let run = |cmd: &Cmd| -> Result<Output, ProcError> {
                commands.borrow_mut().push(cmd.clone());
                let stdout = match (cmd.program.to_str(), cmd.args.as_slice()) {
                    (Some("clippy-driver"), [flag, topic]) if flag == "-W" && topic == "help" => {
                        include_bytes!("../../clippy/fixtures/lint_groups_help.txt").to_vec()
                    }
                    (Some("cargo"), [action, ..]) if action == "locate-project" => {
                        format!("{}\n", dir.0.join("Cargo.toml").display()).into_bytes()
                    }
                    _ => vec![],
                };
                Ok(Output { code: Some(0), stdout, stderr: vec![] })
            };
            let host = Host {
                run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
                skipped: &Default::default(), base: None, only: &[],
            };
            let got = run_rules_counted_with(&file, &dir.0, &[], &host, &[]);
            let clippy_runs: Vec<_> = got.iter().filter(|run| run.engine == Engine::Clippy).collect();
            assert_eq!(clippy_runs.len(), 7, "{case}: clippy rules");
            for (id, _) in rules {
                let result = clippy_runs.iter().find(|run| run.rule == id).unwrap_or_else(|| panic!("{case}: missing {id}"));
                if excluded.contains(&id) {
                    assert_eq!(result.no_files.as_deref(), Some("its paths match no file in the rule file's folder"), "{case}: {id}");
                    assert_eq!(result.outcome, RuleOutcome::Findings(vec![]), "{case}: {id}");
                } else {
                    assert_eq!(result.no_files, None, "{case}: {id}");
                }
            }
            let commands = commands.borrow();
            let clippy: Vec<_> = commands.iter().filter(|cmd| cmd.args.first().is_some_and(|arg| arg == "clippy")).collect();
            if excluded.len() == 7 {
                assert!(clippy.is_empty(), "{case}: cargo clippy ran: {clippy:?}");
            } else {
                assert!(!clippy.is_empty(), "{case}: cargo clippy did not run");
                for (id, lint) in rules {
                    if excluded.contains(&id) {
                        assert!(clippy.iter().all(|cmd| cmd.args.iter().all(|arg| !arg.to_string_lossy().contains(lint))), "{case}: {id} reached clippy: {clippy:?}");
                    } else {
                        let expected = format!("--warn={lint}");
                        assert!(clippy.iter().any(|cmd| cmd.args.iter().any(|arg| arg.to_string_lossy() == expected)), "{case}: {id} missing {expected}: {clippy:?}");
                    }
                }
            }
        });
        if result.is_err() {
            failed.push(case);
        } else {
            eprintln!("{case}: passed");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
