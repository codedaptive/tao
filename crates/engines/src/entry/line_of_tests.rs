// codechi:test zut
use super::line_of;

#[test]
fn line_of_rows() {
    let rows: &[(&str, &'static [&str], &str, Option<&str>)] = &[
        ("shorter first", &["1", "1.2"], "1.2.3", Some("1")),
        ("longer first", &["1.2", "1"], "1.2.3", Some("1.2")),
        ("exact version", &["0.17"], "0.17", Some("0.17")),
        ("extra component", &["0.17"], "0.17.4", Some("0.17")),
        ("textual prefix only", &["0.17"], "0.170.1", None),
        ("fewer components", &["0.1.95"], "0.1", None),
        ("different component", &["0.1.95"], "0.1.96", None),
    ];
    for &(name, lines, version, want) in rows {
        assert_eq!(line_of(lines, version), want, "{name}");
    }
}
