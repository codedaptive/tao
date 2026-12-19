use ports::Files;
use rules::{Problem, RuleFile};
use std::path::Path;

pub(crate) fn parse_rule_file_at(files: &dyn Files, path: &Path) -> Result<RuleFile, Vec<Problem>> {
    let text = files.read_text(path).map_err(|e| {
        vec![Problem {
            line: 0,
            col: 0,
            what: format!("cannot read {}: {e}", path.display()),
            fix: "Pass the path of a readable tao.toml.".to_string(),
        }]
    })?;
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    RuleFile::parse(&text, folder)
}
