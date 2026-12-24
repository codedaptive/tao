// codechi:test zut
use crate::test_json::to_json;
use crate::NotApplicable;
use rules::Engine;

#[test]
fn serializes_rule_engine_and_why_in_order() {
    let item = NotApplicable {
        rule: "swift-x".to_string(),
        engine: Engine::SwiftLint,
        why: "reports only what a change adds; run with --base".to_string(),
    };
    assert_eq!(
        to_json(&item),
        r#"{"rule":"swift-x","engine":"swiftlint","why":"reports only what a change adds; run with --base"}"#
    );
}
