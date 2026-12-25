use std::fs;
use std::path::Path;

use rules::{RelPath, RuleFile, RuleOutcome};

pub(crate) fn run_rule(
    folder: &Path,
    engine: &str,
    check: &str,
    params: &str,
    only: &[RelPath],
    ports: engines::EnginePorts<'_>,
) -> Vec<RuleOutcome> {
    let path = folder.join("tao.toml");
    let text = format!("version = 1\n[[rule]]\nid = \"test-rule\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n{params}");
    fs::write(&path, &text).unwrap();
    let file = RuleFile::parse_at(&path, &text).unwrap();
    engines::run_rules_versioned_at(&file, folder, only, None, ports)
        .runs.into_iter().map(|run| run.outcome).collect()
}
