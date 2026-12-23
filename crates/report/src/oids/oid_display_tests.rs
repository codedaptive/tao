// codechi:test zut
use crate::Oid;

#[test]
fn display_writes_the_lowercase_text() {
    let short = Oid::parse("ABCDEF0123456789ABCDEF0123456789ABCDEF01").unwrap();
    assert_eq!(short.to_string(), "abcdef0123456789abcdef0123456789abcdef01");
    let oid = Oid::parse("ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789");
    assert_eq!(
        oid.map(|o| o.to_string()),
        Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".to_string())
    );
}
