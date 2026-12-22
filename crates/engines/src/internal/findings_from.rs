use crate::in_scope::in_scope;
use crate::types::Hit;
use rules::{Finding, RelPath, Rule, RuleFile};

pub(crate) fn findings_from(file: &RuleFile, rule: &Rule, hits: Vec<Hit>, only: &[RelPath]) -> Vec<Finding> {
    hits.into_iter()
        .filter(|hit| in_scope(rule, &hit.path, only))
        .map(|hit| {
            let owner = file.owner_for(&hit.path).map(str::to_string);
            let mut finding = Finding::new(
                rule.id.clone(),
                (rule.engine, rule.kind, rule.severity),
                hit.path,
                hit.line.filter(|line| *line != 0),
                hit.col,
                hit.what,
                rule.fix.clone(),
            );
            finding.owner = owner;
            finding.library = rule.library.clone();
            finding.sample = rule.sample.clone();
            finding
        })
        .collect()
}
