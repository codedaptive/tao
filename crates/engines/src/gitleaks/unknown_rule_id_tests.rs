// codechi:test zut
use super::{error_lines, unknown_rule_id};
use procio::Output;

#[test]
fn unknown_rule_id_is_gitleaks_words_about_a_part_of_the_check() {
    let said = Some("Requested rule no-such-rule not found in rules");
    let stderr = error_lines(include_bytes!("fixtures/unknown_rule.txt"));
    let rows: [(&str, &str, &[u8], Option<&str>); 8] = [
        ("first of two matches", "a,b", b"Requested rule b not found in rules\nRequested rule a not found in rules", Some("Requested rule b not found in rules")),
        ("extra prefix", "a", b"extra Requested rule a not found in rules", None),
        ("extra suffix", "a", b"Requested rule a not found in rules extra", None),
        ("the check itself", "no-such-rule", &stderr, said),
        ("a part of a comma list", "aws-access-token,no-such-rule", &stderr, said),
        ("another id", "aws-access-token", &stderr, None),
        ("an id the named one only starts with", "no-such", &stderr, None),
        ("an id that only starts with the named one", "no-such-rule-2", &stderr, None),
    ];
    for (name, check, stderr, want) in rows {
        let out = Output { code: Some(1), stdout: Vec::new(), stderr: stderr.to_vec() };
        assert_eq!(unknown_rule_id(&out, check), want.map(str::to_string), "{name}");
    }
}
