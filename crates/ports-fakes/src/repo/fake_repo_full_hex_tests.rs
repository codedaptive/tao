// codechi:test zut
use super::fake_repo_full_hex::full_hex;
use ports::Oid;

#[test]
fn full_hex_cases() {
    let mut failed = Vec::new();
    for (name, input, expected) in [
        (
            "40 upper-case",
            "ABCDEF0123ABCDEF0123ABCDEF0123ABCDEF0123",
            Some("abcdef0123abcdef0123abcdef0123abcdef0123"),
        ),
        (
            "64 mixed-case",
            "0123456789AbCdEf0123456789AbCdEf0123456789AbCdEf0123456789AbCdEf",
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
        ),
        (
            "40 lower-case",
            "abcdef0123abcdef0123abcdef0123abcdef0123",
            Some("abcdef0123abcdef0123abcdef0123abcdef0123"),
        ),
        ("39 hex", "abcdef0123abcdef0123abcdef0123abcdef012", None),
        ("41 hex", "abcdef0123abcdef0123abcdef0123abcdef01234", None),
        ("63 hex", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcde", None),
        ("65 hex", "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0", None),
        ("40 non-hex", "abcdef0123abcdef0123abcdef0123abcdef012g", None),
        ("named revision", "base", None),
    ] {
        if full_hex(&Oid(input.into())) != expected.map(|text| Oid(text.into())) {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
