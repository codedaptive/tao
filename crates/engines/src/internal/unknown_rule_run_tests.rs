// codechi:test zut
//! ZUT for unknown_rule_run.rs: a Failed run on Tessera naming the id, with no count and no files.

use crate::types::RuleRun;
use crate::unknown_rule_run::unknown_rule_run;
use rules::{Engine, RuleOutcome};

#[test]
fn an_unknown_id_is_failed_on_tessera() {
    let cases = [("ghost", "no rule ghost in the rule file"), ("a-b", "no rule a-b in the rule file")];
    for (id, stderr) in cases {
        let outcome = RuleOutcome::Failed { rule: id.into(), engine: Engine::Tessera, code: None, stderr: stderr.into(), errors: Vec::new() };
        let want = RuleRun { files: Some(Vec::new()), ..RuleRun::new(id.into(), Engine::Tessera, outcome, None) };
        assert_eq!(unknown_rule_run(id), want, "{id}");
    }
}
