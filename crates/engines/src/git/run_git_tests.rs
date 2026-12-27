// codechi:test zut
use super::{run_git, GIT};
use crate::host::Host;
use crate::types::Stop;
use rules::{Rule, RuleFile};
use std::cell::Cell;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-git-folder";

fn rule(check: &str, params: &str) -> Rule {
    let text = format!(
        "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"{check}\"\nfix = \"f\"\nparams = {{ {params} }}\n"
    );
    RuleFile::parse(&text, Path::new(FOLDER)).unwrap().rules.remove(0)
}

#[test]
fn run_git_runs_each_check_by_its_own_flow() {
    let ratio = "max_ratio = 1.5, floor = 40, test_paths = [\"tests/**\"]";
    let co = "changed = [\"src/**\"], with = [\"docs/INTERFACE.md\"]";
    let ca = "changed = [\"docs/**\"], adds = [\"^version: \"]";
    let failed = |stderr: &str| Stop::Failed { code: None, stderr: stderr.to_string() };
    let mut unknown = rule("test_ratio", co);
    unknown.check = "unknown".into();
    let cases = [
        ("unknown check with co_change's params", unknown, Some("abc123"), failed("git param max_ratio: a git rule needs it")),
        ("line_refs with test_ratio's params", rule("line_refs", ratio), Some("abc123"), failed("git param extensions: a git rule needs it")),
        ("co_change with test_ratio's params", rule("co_change", ratio), Some("abc123"), failed("git param changed: a git rule needs it")),
        ("test_ratio with co_change's params", rule("test_ratio", co), Some("abc123"), failed("git param max_ratio: a git rule needs it")),
        ("change_adds with co_change's params", rule("change_adds", co), Some("abc123"), failed("git param adds: a git rule needs it")),
        (
            "change_adds with no base",
            rule("change_adds", ca),
            None,
            Stop::NotAvailable { why: "reports only what a change adds; run with --base".to_string() },
        ),
        (
            "co_change with no base",
            rule("co_change", co),
            None,
            Stop::NotAvailable { why: "reports only what a change adds; run with --base".to_string() },
        ),
    ];
    for (name, rule, base, want) in cases {
        let host = Host { ports: crate::fake_ports::fake_ports(), run: &|_| unreachable!(), on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), uncertain: &Default::default(), base, only: &[], settings: &[] };
        assert_eq!(run_git(&GIT, &rule, Path::new(FOLDER), &host), Err(want), "{name}");
    }
}
