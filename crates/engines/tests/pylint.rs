// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use engines::run_rules_versioned_at;
use rules::{Engine, RelPath, RuleOutcome};

#[path = "support/path_without.rs"]
mod path_without;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("engines-zit-{}-pylint", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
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
fn pylint_rule_reports_findings_clean_config_and_absence() {
    let folder = TempFolder::new();
    let original_path = PathGuard(std::env::var_os("PATH"));
    let path = original_path.0.as_ref().unwrap();
    std::env::set_var("PATH", std::env::join_paths(
        std::iter::once(Path::new("/opt/homebrew/bin").to_path_buf()).chain(std::env::split_paths(path))
    ).unwrap());
    fs::write(folder.0.join("pylint.rc"), "[MESSAGES CONTROL]\ndisable=C0121\n").unwrap();

    let violation = "import os\nvalue = None\nif value == None:\n    pass\n";
    let clean = "\"\"\"Doc.\"\"\"\nVALUE = None\nif VALUE is None:\n    pass\n";
    let cases = [
        ("violation", violation, false, false, 1, None, "example.py"),
        ("clean", clean, false, false, 0, None, "example.py"),
        ("config disables C0121", violation, true, false, 1, None, "example.py"),
        ("pylint absent", violation, false, true, 0, None, "example.py"),
        ("pyproject ignore", violation, false, false, 1, Some("[tool.pylint.main]\nignore = [\"example.py\"]\n"), "example.py"),
        ("pyproject ignore-paths", violation, false, false, 1, Some("[tool.pylint.main]\nignore-paths = ['.*pkg.*']\n"), "pkg/example.py"),
        ("pyproject ignore-patterns", violation, false, false, 1, Some("[tool.pylint.main]\nignore-patterns = ['^example']\n"), "example.py"),
    ];
    let mut failed = Vec::new();
    for (name, source, config, absent, count, pyproject, at) in cases {
        let result = std::panic::catch_unwind(|| {
            let pyproject_path = folder.0.join("pyproject.toml");
            if let Some(text) = pyproject {
                fs::write(&pyproject_path, text).unwrap();
            } else if pyproject_path.exists() {
                fs::remove_file(&pyproject_path).unwrap();
            }
            for old in ["example.py", "pkg/example.py"] {
                if folder.0.join(old).exists() {
                    fs::remove_file(folder.0.join(old)).unwrap();
                }
            }
            fs::create_dir_all(folder.0.join(at).parent().unwrap()).unwrap();
            fs::write(folder.0.join(at), source).unwrap();
            fs::write(folder.0.join("tao.toml"), format!(
                "version = 1\n[[rule]]\nid = \"none-comparison\"\nengine = \"pylint\"\ncheck = \"C0121\"\nfix = \"Use identity for None.\"\n{}",
                if config { "config = \"pylint.rc\"\n" } else { "" }
            )).unwrap();
            let file = read_rule_file::read_rule_file(&folder.0.join("tao.toml")).unwrap();
            let _path_guard = if absent {
                let guard = PathGuard(std::env::var_os("PATH"));
                std::env::set_var("PATH", path_without::path_without(guard.0.as_ref().unwrap(), "pylint"));
                Some(guard)
            } else {
                None
            };
            let runs = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports()).runs;
            assert_eq!(runs.len(), 1, "{name}: {runs:?}");
            if absent {
                assert_eq!(runs[0].outcome, RuleOutcome::NotAvailable {
                    rule: "none-comparison".into(), engine: Engine::Pylint,
                    why: "pylint not found on PATH".into(),
                }, "{name}");
                return;
            }
            let RuleOutcome::Findings(findings) = &runs[0].outcome else {
                panic!("{name}: expected findings, got {:?}", runs[0].outcome);
            };
            assert_eq!(findings.len(), count, "{name}: {findings:?}");
            if count == 1 {
                let finding = &findings[0];
                assert_eq!(finding.rule, "none-comparison", "{name}");
                assert_eq!(finding.path, RelPath::new(at), "{name}");
                assert_eq!(finding.line(), Some(3), "{name}");
                assert_eq!(finding.col, Some(4), "{name}");
                assert_eq!(finding.what, "Comparison 'value == None' should be 'value is None'", "{name}");
                assert_eq!(finding.fix, "Use identity for None.", "{name}");
            }
        });
        if result.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
