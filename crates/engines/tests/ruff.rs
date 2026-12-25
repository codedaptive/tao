// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/git.rs"]
mod git_support;
#[path = "support/read_rule_file.rs"]
mod read_rule_file;
use std::fs;

use engines::{availability_in, Availability};
use rules::{Engine, RelPath, RuleOutcome};

fn run_check(folder: &std::path::Path, check: &str) -> RuleOutcome {
    git_support::git(folder, &["init", "-q"], b"");
    fs::write(folder.join("tao.toml"), format!("version = 1\n[[rule]]\nid = \"test-rule\"\nengine = \"ruff\"\ncheck = \"{check}\"\nfix = \"f\"\n")).unwrap();
    let file = read_rule_file::read_rule_file(&folder.join("tao.toml")).unwrap();
    let mut runs = engines::run_rules_versioned_at(&file, folder, &[], None, disk_ports::disk_ports()).runs;
    assert_eq!(runs.len(), 1, "{runs:?}");
    runs.remove(0).outcome
}

#[test]
fn ruff_reports_e711_but_not_other_rules_or_clean_lines() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ruff", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::Ruff, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("example.py"), "import os\nvalue = None\nif value == None:\n    pass\nif value is None:\n    pass\n").unwrap();
    let result = run_check(&folder, "E711");
    fs::remove_dir_all(&folder).unwrap();
    let RuleOutcome::Findings(hits) = result else { panic!("expected findings, got {result:?}") };
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("example.py"));
    assert_eq!(hits[0].line, Some(3));
    assert_eq!(hits[0].col, Some(13));
    assert!(hits[0].what.contains("None"), "{:?}", hits[0]);
}

#[test]
fn ruff_reports_e711_past_noqa_comments() {
    let cases = [
        ("line noqa", "value = None\nif value == None:  # noqa: E711\n    pass\n"),
        ("file noqa", "# ruff: noqa\nvalue = None\nif value == None:\n    pass\n"),
    ];
    let mut outcomes = Vec::new();
    for (index, (name, text)) in cases.into_iter().enumerate() {
        let folder = std::env::temp_dir().join(format!("engines-zit-{}-ruff-noqa-{index}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let folder = fs::canonicalize(folder).unwrap();
        assert_eq!(availability_in(Engine::Ruff, &folder, disk_ports::disk_ports()), Availability::Available);
        fs::write(folder.join("example.py"), text).unwrap();
        let result = run_check(&folder, "E711");
        fs::remove_dir_all(&folder).unwrap();
        let RuleOutcome::Findings(hits) = result else { panic!("expected findings, got {result:?}") };
        let hits = hits.into_iter().map(|hit| (hit.path, hit.line, hit.col)).collect::<Vec<_>>();
        outcomes.push((name, hits));
    }
    assert_eq!(outcomes, vec![
        ("line noqa", vec![(RelPath::new("example.py"), Some(2), Some(13))]),
        ("file noqa", vec![(RelPath::new("example.py"), Some(3), Some(13))]),
    ]);
}

#[test]
fn d1_ruff_prefix_finds_both_real_diagnostics() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ruff-prefix", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::Ruff, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("example.py"), "value = None\nif value == None: pass\n").unwrap();
    let result = run_check(&folder, "E7");
    fs::remove_dir_all(&folder).unwrap();
    let RuleOutcome::Findings(hits) = result else { panic!("expected findings, got {result:?}") };
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert_eq!(hits[0].path, RelPath::new("example.py"));
    assert_eq!(hits[0].line, Some(2));
    assert_eq!(hits[0].col, Some(13));
    assert_eq!(hits[0].what, "Comparison to `None` should be `cond is None`");
    assert_eq!(hits[1].path, RelPath::new("example.py"));
    assert_eq!(hits[1].line, Some(2));
    assert_eq!(hits[1].col, Some(17));
    assert_eq!(hits[1].what, "Multiple statements on one line (colon)");
}
