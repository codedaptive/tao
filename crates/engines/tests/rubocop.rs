// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use engines::run_rules_versioned_at;
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/git.rs"]
mod git_support;
#[path = "support/path_without.rs"]
mod path_without;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-rubocop-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

struct PathGuard(Option<OsString>);

impl Drop for PathGuard {
    fn drop(&mut self) {
        match &self.0 {
            Some(path) => std::env::set_var("PATH", path),
            None => std::env::remove_var("PATH"),
        }
    }
}

#[test]
fn rubocop_rule_reports_findings_clean_todo_and_absence() {
    let original = PathGuard(std::env::var_os("PATH"));
    std::env::set_var("PATH", std::env::join_paths(
        std::iter::once(Path::new("/opt/homebrew/bin").to_path_buf())
            .chain(std::env::split_paths(original.0.as_ref().unwrap()))
    ).unwrap());

    let run_case = |name| {
        let folder = TempFolder::new(name);
        git_support::git(&folder.0, &["init", "-q"], b"");
        let source = match name {
            "clean" | "subfolder-exclude" | "subfolder-todo" => "# frozen_string_literal: true\n\ndef sample\n  nil\nend\n",
            _ => "# frozen_string_literal: true\n\ndef sample\n  first = 1\n  second = 2 # rubocop:disable Lint/UselessAssignment\n  nil\nend\n",
        };
        if name == "absent-no-ruby" {
            fs::write(folder.0.join("README.md"), "No Ruby files.\n").unwrap();
        } else {
            fs::write(folder.0.join("example.rb"), source).unwrap();
        }
        fs::write(folder.0.join("tao.toml"), "version = 1\n[[rule]]\nid = \"unused-local\"\nengine = \"rubocop\"\ncheck = \"Lint/UselessAssignment\"\nfix = \"Remove the unused assignment.\"\n").unwrap();
        if name == "todo" {
            fs::write(folder.0.join(".rubocop.yml"), "inherit_from: .rubocop_todo.yml\n").unwrap();
            fs::write(folder.0.join(".rubocop_todo.yml"), "Lint/UselessAssignment:\n  Exclude:\n    - 'example.rb'\n").unwrap();
        }
        if name == "subfolder-exclude" || name == "subfolder-todo" {
            fs::create_dir(folder.0.join("lib")).unwrap();
            fs::write(folder.0.join("lib/other.rb"), "# frozen_string_literal: true\n\ndef sample\n  first = 1\n  nil\nend\n").unwrap();
            let exclude = "Lint/UselessAssignment:\n  Exclude:\n    - 'other.rb'\n";
            if name == "subfolder-exclude" {
                fs::write(folder.0.join("lib/.rubocop.yml"), exclude).unwrap();
            } else {
                fs::write(folder.0.join("lib/.rubocop.yml"), "inherit_from: .rubocop_todo.yml\n").unwrap();
                fs::write(folder.0.join("lib/.rubocop_todo.yml"), exclude).unwrap();
            }
        }
        let file = read_rule_file::read_rule_file(&folder.0.join("tao.toml")).unwrap();
        let _path_guard = if name == "absent" || name == "absent-no-ruby" {
            let guard = PathGuard(std::env::var_os("PATH"));
            std::env::set_var("PATH", path_without::path_without(guard.0.as_ref().unwrap(), "rubocop"));
            Some(guard)
        } else { None };
        let runs = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports()).runs;
        assert_eq!(runs.len(), 1, "{name}: {runs:?}");
        assert_eq!(runs[0].no_files, None, "{name}");
        match name {
            "absent" | "absent-no-ruby" => assert_eq!(runs[0].outcome, RuleOutcome::NotAvailable {
                rule: "unused-local".into(), engine: Engine::Rubocop, why: "rubocop not found on PATH".into(),
            }, "{name}"),
            "todo" => {
                let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                    panic!("{name}: expected failure, got {:?}", runs[0].outcome);
                };
                assert!(stderr.contains(".rubocop_todo.yml"), "{name}: {stderr}");
            }
            "subfolder-exclude" | "subfolder-todo" => {
                let RuleOutcome::Failed { stderr, .. } = &runs[0].outcome else {
                    panic!("{name}: expected failure, got {:?}", runs[0].outcome);
                };
                assert!(stderr.contains(&Path::new("lib").join(".rubocop.yml").display().to_string()), "{name}: {stderr}");
                let token = if name == "subfolder-exclude" { "other.rb" } else { ".rubocop_todo.yml" };
                assert!(stderr.contains(token), "{name}: {stderr}");
            }
            _ => {
                let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                    panic!("{name}: expected findings, got {:?}", runs[0].outcome);
                };
                let expected: &[(u32, u32, &str)] = if name == "clean" { &[] } else {
                    &[(4, 3, "Useless assignment to variable - `first`."),
                      (5, 3, "Useless assignment to variable - `second`.")]
                };
                assert_eq!(findings.len(), expected.len(), "{name}: {findings:?}");
                for (finding, (line, col, what)) in findings.iter().zip(expected) {
                    assert_eq!(finding.rule, "unused-local", "{name}");
                    assert_eq!(finding.path, RelPath::new("example.rb"), "{name}");
                    assert_eq!(finding.line(), Some(*line), "{name}");
                    assert_eq!(finding.col, Some(*col), "{name}");
                    assert_eq!(finding.what, *what, "{name}");
                    assert_eq!(finding.fix, "Remove the unused assignment.", "{name}");
                }
            }
        }
    };

    let mut failed = std::thread::scope(|scope| {
        let rows: Vec<_> = ["violation", "clean", "todo", "subfolder-exclude", "subfolder-todo"].into_iter().map(|name| {
            let run_case = &run_case;
            (name, scope.spawn(move || std::panic::catch_unwind(|| run_case(name))))
        }).collect();
        rows.into_iter().filter_map(|(name, handle)| {
            if handle.join().unwrap().is_err() { Some(name) } else { None }
        }).collect::<Vec<_>>()
    });
    if std::panic::catch_unwind(|| run_case("absent")).is_err() { failed.push("absent"); }
    if std::panic::catch_unwind(|| run_case("absent-no-ruby")).is_err() { failed.push("absent-no-ruby"); }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
