// codechi:test zit
use super::super::real_ports::real_ports;
use super::super::rule_availability_at::rule_availability_at;
use engines::Availability;
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn rule_availability_at_answers_without_a_path_lookup() {
    let rule = Rule::new("t", Engine::Tessera, "x");
    assert_eq!(
        rule_availability_at(&rule, Path::new(env!("CARGO_MANIFEST_DIR")), real_ports()),
        Availability::NotAvailable { why: engines::entry_of(Engine::Tessera).never.unwrap().to_string() },
    );
    let missing = std::env::temp_dir().join(format!("cctao-rule-availability-missing-{}", std::process::id()));
    let io_error = std::fs::canonicalize(&missing).unwrap_err();
    assert_eq!(
        rule_availability_at(&rule, &missing, real_ports()),
        Availability::NotAvailable {
            why: format!("cannot resolve the rule file's folder {}: {io_error}", missing.display()),
        },
    );
}
