// codechi:test zit
#[path = "support/disk_ports.rs"]
mod disk_ports;
#[path = "support/git.rs"]
mod git_support;
#[path = "support/run_rule.rs"]
mod run_rule;
use std::fs;

use engines::{availability_in, Availability};
use rules::{Engine, RelPath, RuleOutcome};

#[test]
fn ruff_reports_e711_but_not_other_rules_or_clean_lines() {
    let folder = std::env::temp_dir().join(format!("engines-zit-{}-ruff", std::process::id()));
    fs::create_dir(&folder).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    assert_eq!(availability_in(Engine::Ruff, &folder, disk_ports::disk_ports()), Availability::Available);
    fs::write(folder.join("example.py"), "import os\nvalue = None\nif value == None:\n    pass\nif value is None:\n    pass\n").unwrap();
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "ruff", "E711", "", &[], disk_ports::disk_ports());
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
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
    let mut observed = Vec::new();
    for (index, (name, text)) in cases.into_iter().enumerate() {
        let folder = std::env::temp_dir().join(format!("engines-zit-{}-ruff-noqa-{index}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        let folder = fs::canonicalize(folder).unwrap();
        assert_eq!(availability_in(Engine::Ruff, &folder, disk_ports::disk_ports()), Availability::Available);
        fs::write(folder.join("example.py"), text).unwrap();
        git_support::git(&folder, &["init", "-q"], b"");
        let outcomes = run_rule::run_rule(&folder, "ruff", "E711", "", &[], disk_ports::disk_ports());
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(outcomes.len(), 1, "{outcomes:?}");
        let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
        let hits = hits.iter().map(|hit| (hit.path.clone(), hit.line, hit.col)).collect::<Vec<_>>();
        observed.push((name, hits));
    }
    assert_eq!(observed, vec![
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
    git_support::git(&folder, &["init", "-q"], b"");
    let outcomes = run_rule::run_rule(&folder, "ruff", "E7", "", &[], disk_ports::disk_ports());
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    let RuleOutcome::Findings(hits) = &outcomes[0] else { panic!("expected findings, got {:?}", outcomes[0]) };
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
