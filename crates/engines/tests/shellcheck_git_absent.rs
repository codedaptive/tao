// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/env_guard.rs"]
mod env_guard;
#[path = "support/path_without.rs"]
mod path_without;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
#[path = "support/temp_folder.rs"]
mod temp_folder;

use engines::run_rules_versioned_at;
use env_guard::EnvGuard;
use path_without::path_without;
use read_rule_file::read_rule_file;
use rules::{Engine, RuleOutcome};
use std::env::var_os;
use std::fs;
use temp_folder::TempFolder;

#[test]
fn shellcheck_outside_repository_without_git_fails_version_control_unavailable() {
    let folder = TempFolder::new("shellcheck-git-absent");
    assert!(
        !folder.0.ancestors().any(|dir| dir.join(".git").exists()),
        "git absent outside repository: .git exists at or above temporary folder"
    );
    fs::write(folder.0.join("quote.sh"), "#!/bin/sh\nname=$1\necho $name\n").unwrap();
    fs::write(folder.0.join("tao.toml"), r#"version = 1
[[rule]]
id = "quote"
engine = "shellcheck"
check = "SC2086"
kind = "quality"
severity = "warning"
fix = "Quote the variable."
"#).unwrap();
    let file = read_rule_file(&folder.0.join("tao.toml")).unwrap();
    let _path = EnvGuard::set("PATH", path_without(&var_os("PATH").unwrap(), "git"));
    let runs = run_rules_versioned_at(&file, &folder.0, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].outcome, RuleOutcome::Failed {
        rule: "quote".into(),
        engine: Engine::ShellCheck,
        code: None,
        stderr: "version control unavailable".into(),
        errors: Vec::new(),
    });
}
