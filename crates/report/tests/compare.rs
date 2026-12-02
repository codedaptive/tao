#[allow(dead_code)]
mod common;

use common::git_repo::{write, GitRepo};
use report::{build_report_compared, BaseMode};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, RuleOutcome, Severity};

fn finding(line: u32) -> Finding {
    Finding::new("r", (Engine::Clippy, Kind::Quality, Severity::Error), RelPath::new("a.rs"), line, None, "violation", "fix")
}

#[test]
fn compares_base_commit_and_working_tree_lines() {
    for (name, base_text, head_text) in [
        ("lf", b"different\nsame\n".as_slice(), b"insert\ndifferent\nsame\n".as_slice()),
        ("crlf", b"different\r\nsame\r\n".as_slice(), b"insert\r\ndifferent\r\nsame\r\n".as_slice()),
    ] {
        let repo = GitRepo::new(name, base_text);
        write(&repo.dir, "a.rs", head_text);
        let rules = RuleFile::new(repo.dir.clone());
        let report = build_report_compared(
            &rules,
            vec![("r".into(), RuleOutcome::Findings(vec![finding(3), finding(2)]))],
            (&repo.dir, &repo.base),
            vec![finding(2)],
            vec![],
        ).unwrap();
        assert_eq!(report.base_mode, Some(BaseMode::Compare), "{name}");
        assert_eq!(report.findings, vec![finding(2)], "{name}");
    }
}
