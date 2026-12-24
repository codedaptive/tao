// codechi:test zit
use crate::entry::TempDir;
use crate::ruff::ruff_project_rule_read;
use rules::{Engine, Kind, RelPath, RuleFile, Severity};
use std::path::Path;

#[test]
fn ruff_project_rule_uses_only_the_discovered_project_selectors() {
    let root = TempDir::write(&host::Disk, "ruff-project-rule", "ruff.toml", "[lint]\nselect = ['F']\n").unwrap();
    let own = root.path.join("own.toml");
    std::fs::write(&own, "[lint]\nselect = ['E']\n").unwrap();
    let file = RuleFile::parse(
        "version = 1\n[[rule]]\nid = 'other'\nengine = 'ruff'\ncheck = 'E'\nconfig = 'own.toml'\nfix = 'f'\n",
        Path::new("."),
    ).unwrap();
    let rule = ruff_project_rule_read(&file, &root.path, crate::disk_ports::disk_ports()).unwrap().unwrap();
    std::fs::remove_file(own).unwrap();
    assert_eq!(rule.id, "ruff-project");
    assert_eq!(rule.engine, Engine::Ruff);
    assert_eq!(rule.kind, Kind::Quality);
    assert_eq!(rule.severity, Severity::Warning);
    assert_eq!(rule.check, "F");
    assert_eq!(rule.fix, "Follow ruff's advice for <code>, or turn it off in tao.toml.");
    assert!(rule.config.is_none() && rule.params.is_empty() && rule.paths.is_empty());
    assert!(rule.applies(&RelPath::new("any/file.py")));
}
