// codechi:test zut
use super::{missing_of, RuffMerge, SilencedHit};
use crate::types::Hit;
use rules::{Finding, RelPath, RuleFile, SettingsWin};
use std::path::Path;

#[test]
fn missing_of_keeps_only_unreported_selected_hits() {
    let rows = [
        ("selected and missing", "r", false, false, false, true),
        ("already reported", "r", true, false, false, false),
        ("outside only", "r", false, true, false, false),
        ("project code selected by tao", "ruff-project", false, false, true, false),
    ];
    for (name, id, held, restricted, tao_selects, kept) in rows {
        let text = format!("version = 1\n[[rule]]\nid = '{id}'\nengine = 'ruff'\ncheck = 'F401'\nfix = 'f'\n");
        let rule = RuleFile::parse(&text, Path::new(".")).unwrap().rules.remove(0);
        let hit = Hit { path: RelPath::new("tests/x.py"), line: Some(1), col: Some(8), what: "unused import".into() };
        let findings = if held { vec![Finding::new(id, (rule.engine, rule.kind, rule.severity), RelPath::new("tests/x.py"), 1, Some(8), "unused import", "f")] } else { vec![] };
        let only = if restricted { vec![RelPath::new("src")] } else { vec![] };
        let merge = RuffMerge { settings_win: SettingsWin::Project, tao: vec![], tao_checks: if tao_selects { vec!["F".into()] } else { vec![] }, found: None, settings: vec![], stripped: vec![] };
        let expected = if kept { vec![SilencedHit { rule: "r".into(), code: "F401".into(), path: RelPath::new("tests/x.py"), project_side: true }] } else { vec![] };
        assert_eq!(missing_of(&rule, &findings, &[("F401".into(), hit)], &only, &merge), expected, "{name}");
    }
}
