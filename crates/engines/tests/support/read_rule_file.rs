use std::path::Path;

use rules::{Problem, RuleFile};

pub fn read_rule_file(path: &Path) -> Result<RuleFile, Vec<Problem>> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        vec![Problem {
            line: 0,
            col: 0,
            what: format!("cannot read {}: {e}", path.display()),
            fix: "Pass the path of a readable tao.toml.".to_string(),
        }]
    })?;
    RuleFile::parse_at(path, &text)
}
