// codechi:test zut
use super::{missing_of, RuffMerge, SilencedHit};
use crate::types::Hit;
use rules::{Finding, RelPath, RuleFile, SettingsWin};
use std::path::Path;

#[test]
fn missing_of_keeps_only_unreported_selected_hits() {
    use SettingsWin::{Project, Tao};
    let kept = Some(("r", true));
    let rows = [
        ("selected and missing", "r", "F401", None, None, "", false, Project, kept),
        ("already reported", "r", "F401", Some(("tests/x.py", 1, 8, "unused import")), None, "", false, Project, None),
        ("different path", "r", "F401", Some(("tests/y.py", 1, 8, "unused import")), None, "", false, Project, kept),
        ("different line", "r", "F401", Some(("tests/x.py", 2, 8, "unused import")), None, "", false, Project, kept),
        ("different column", "r", "F401", Some(("tests/x.py", 1, 9, "unused import")), None, "", false, Project, kept),
        ("different message", "r", "F401", Some(("tests/x.py", 1, 8, "other")), None, "", false, Project, kept),
        ("unselected code", "r", "E711", None, None, "", false, Project, None),
        ("outside only", "r", "F401", None, Some("src"), "", false, Project, None),
        ("requested folder", "r", "F401", None, Some("tests"), "", false, Project, kept),
        ("requested file", "r", "F401", None, Some("tests/x.py"), "", false, Project, kept),
        ("outside rule paths", "r", "F401", None, None, "paths = ['src/**']", false, Project, None),
        ("project code selected by tao", "ruff-project", "F401", None, None, "", true, Project, None),
        ("tao preference project rule", "ruff-project", "F401", None, None, "", false, Tao, Some(("ruff-project", true))),
        ("tao preference other rule", "r", "F401", None, None, "", false, Tao, Some(("r", false))),
    ];
    let mut failed = Vec::new();
    for (name, id, code, reported, requested, paths, tao_selects, settings_win, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = '{id}'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n{paths}\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let hit = Hit { path: RelPath::new("tests/x.py"), line: Some(1), col: Some(8), what: "unused import".into() };
        let findings: Vec<_> = reported.into_iter().map(|(path, line, col, message)| {
            Finding::new(id, (rule.engine, rule.kind, rule.severity), RelPath::new(path), line, Some(col), message, "f")
        }).collect();
        let only: Vec<_> = requested.into_iter().map(RelPath::new).collect();
        let merge = RuffMerge { texts: vec![], unreadable: vec![], settings_win, tao: vec![], tao_checks: if tao_selects { vec!["F".into()] } else { vec![] }, found: None, settings: vec![], stripped: vec![] };
        let expected: Vec<_> = want.into_iter().map(|(rule, project_side)| SilencedHit {
            rule: rule.into(), code: "F401".into(), path: RelPath::new("tests/x.py"), project_side,
        }).collect();
        let got = missing_of(&rule, &findings, &[(code.into(), hit)], &only, &merge);
        if got != expected { failed.push((name, got)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
