use crate::entry::TempDir;
use crate::ruff::ruff_project_rule;
use rules::{Engine, Kind, RelPath, RuleFile, Severity};
use std::path::Path;

#[test]
fn ruff_project_rule_uses_only_the_discovered_project_selectors() {
    let rows = [
        ("selectors", Some("[lint]\nselect = ['E', 'F']\n"), "", Some("E,F")),
        ("missing", None, "", None),
        ("no select", Some("line-length = 88\n"), "", None),
        ("own config is not project", Some("[lint]\nselect = ['F']\n"), "[[rule]]\nid = 'other'\nengine = 'ruff'\ncheck = 'E'\nconfig = 'own.toml'\nfix = 'f'\n", Some("F")),
    ];
    for (name, project, extra, expected) in rows {
        let root = TempDir::write("ruff-project-rule", "tao.toml", "version = 1\n").unwrap();
        let project_path = root.path.join("ruff.toml");
        let own = root.path.join("own.toml");
        if let Some(text) = project { std::fs::write(&project_path, text).unwrap(); }
        if !extra.is_empty() { std::fs::write(&own, "[lint]\nselect = ['E']\n").unwrap(); }
        let file = RuleFile::parse(&format!("version = 1\n{extra}"), Path::new(".")).unwrap();
        let got = ruff_project_rule(&file, &root.path);
        match (got, expected) {
            (None, None) => {},
            (Some(rule), Some(check)) => {
                assert_eq!((rule.id.as_str(), rule.engine, rule.kind, rule.severity), ("ruff-project", Engine::Ruff, Kind::Quality, Severity::Warning), "{name}");
                assert_eq!(rule.check, check, "{name}");
                assert_eq!(rule.fix, "Follow ruff's advice for <code>, or turn it off in tao.toml.", "{name}");
                assert!(rule.config.is_none() && rule.params.is_empty() && rule.paths.is_empty(), "{name}");
                assert!(rule.applies(&RelPath::new("any/file.py")), "{name}");
            }
            _ => panic!("{name}: unexpected project rule"),
        }
        if project.is_some() { std::fs::remove_file(project_path).unwrap(); }
        if !extra.is_empty() { std::fs::remove_file(own).unwrap(); }
    }
}
