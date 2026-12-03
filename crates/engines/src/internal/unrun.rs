//! `unrun`: a rule file's check made of an outcome per rule, with no engine run.

use crate::types::{CheckedRules, EngineVersion, RuleRun};
use rules::{Rule, RuleFile, RuleOutcome};

/// One run per rule of `file`, in rule-file order, carrying `outcome` of that rule; no engine ran, so each has no
/// count (`raw_chars` None) and no files (`Some(empty)`). `engines` holds each distinct engine of the rules once, in
/// the order the rules first name it, with no version.
pub(crate) fn unrun(file: &RuleFile, outcome: &dyn Fn(&Rule) -> RuleOutcome) -> CheckedRules {
    let runs = file
        .rules
        .iter()
        .map(|rule| RuleRun::new(rule.id.clone(), rule.engine, outcome(rule), None).with_files(Vec::new()))
        .collect();
    let mut engines: Vec<EngineVersion> = Vec::new();
    for rule in &file.rules {
        if !engines.iter().any(|seen| seen.engine == rule.engine) {
            engines.push(EngineVersion { engine: rule.engine, version: None });
        }
    }
    CheckedRules { runs, engines }
}
