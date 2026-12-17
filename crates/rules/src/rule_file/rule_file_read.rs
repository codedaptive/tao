use super::RuleFile;
use crate::Problem;
use std::path::Path;

impl RuleFile {
    pub fn read(path: &Path) -> Result<RuleFile, Vec<Problem>> {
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
}
