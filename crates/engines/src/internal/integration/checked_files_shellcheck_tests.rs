// codechi:test zit
//! ShellCheck checked files use the real script listing and each rule's scope.

use crate::host::Host;
use crate::run_rules_counted_with::run_rules_counted_with;
use procio::{Cmd, Output, ProcError};
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::fs;
use std::path::Path;

#[path = "../../../tests/support/git.rs"]
mod git_support;

#[test]
fn shellcheck_checked_files_are_scoped_per_rule() {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-checked-shell-files", std::process::id()));
    fs::create_dir(&root).unwrap();
    let repo = fs::canonicalize(root).unwrap();
    git_support::git(&repo, &["init", "-q"], b"");
    fs::create_dir(repo.join("bin")).unwrap();
    fs::create_dir(repo.join("lib")).unwrap();
    for (path, contents) in [
        ("bin/deploy", "#!/bin/sh\necho deploy\n"),
        ("bin/build.sh", "echo build\n"),
        ("bin/notes", "plain text\n"),
        ("bin/README.md", "notes\n"),
        ("lib/x.sh", "echo x\n"),
    ] {
        fs::write(repo.join(path), contents).unwrap();
    }
    git_support::git(&repo, &["add", "."], b"");
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "bin-scripts"
engine = "shellcheck"
check = "SC2086"
paths = ["bin/**"]
fix = "f"
[[rule]]
id = "lib-scripts"
engine = "shellcheck"
check = "SC2086"
paths = ["lib/**"]
fix = "f"
"#, Path::new(".")).unwrap();
    let calls = Cell::new(0);
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        assert_eq!(cmd.program, "shellcheck");
        calls.set(calls.get() + 1);
        Ok(Output { code: Some(0), stdout: br#"{"comments":[]}"#.to_vec(), stderr: vec![] })
    };
    let host = Host {
        ports: crate::disk_ports::disk_ports(),
        run: &run, on_path: &|program| program == "shellcheck", raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = run_rules_counted_with(&file, &repo, &[], &host, &[]);
    fs::remove_dir_all(&repo).unwrap();

    assert!(calls.get() > 0, "shellcheck must run");
    assert_eq!(got.len(), 2);
    for (run, expected) in got.iter().zip([
        vec![RelPath::new("bin/build.sh"), RelPath::new("bin/deploy")],
        vec![RelPath::new("lib/x.sh")],
    ]) {
        assert_eq!(run.files, Some(expected));
    }
}
