use super::ChangeAdds;
use crate::types::Hit;
use rules::{RelPath, Rule};

pub(crate) fn change_adds_hit(
    rule: &Rule,
    ca: &ChangeAdds,
    files: &[(RelPath, Vec<(u32, String)>)],
) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (path, lines) in files {
        if !ca.changed.matches(path) || !rule.applies(path) {
            continue;
        }
        for pattern in &ca.adds {
            if lines.iter().any(|(_, text)| pattern.is_match(text)) {
                continue;
            }
            hits.push(Hit {
                path: path.clone(),
                line: lines.first().map(|(number, _)| *number),
                col: None,
                what: format!("changed since the base without adding a line matching {}", pattern.as_str()),
            });
        }
    }
    hits
}
