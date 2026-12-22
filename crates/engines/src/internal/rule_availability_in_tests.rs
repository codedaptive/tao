// codechi:test zut
use crate::rule_availability_in::rule_availability_in;
use crate::types::Availability;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn an_engine_without_an_adapter_cannot_run_its_rule() {
    let rule = Rule::new("slop", Engine::Tessera, "slop");
    assert!(matches!(rule_availability_in(&rule, Path::new("."), crate::fake_ports::fake_ports()), Availability::NotAvailable { .. }));
}
