// codechi:test zut

use super::above_newest::above_newest;

#[test]
fn above_newest_rows() {
    let cases: &[(&str, &[&str], &str, bool)] = &[
        ("minor above", &["0.17"], "0.18.0", true),
        ("longer minor", &["0.17"], "0.170.1", true),
        ("patch above", &["0.1.95"], "0.1.96", true),
        ("minor above three-part line", &["0.1.95"], "0.2.0", true),
        ("major above", &["0.17"], "1.0", true),
        ("in the line", &["0.17"], "0.17.9", false),
        ("below the line", &["0.17"], "0.16.9", false),
        ("fewer parts", &["0.17"], "0", false),
        ("non-numeric suffix", &["0.17"], "0.18.0-dev", false),
        ("non-numeric first part", &["0.17"], "x.1", false),
        ("skip invalid line", &["9.x", "0.17"], "0.18", true),
        ("all lines invalid", &["9.x", "bad"], "10.0", false),
        ("component exceeds u64", &["0.17"], "1.18446744073709551616", false),
        ("empty list", &[], "1.0", false),
        ("newest first, between", &["0.18", "0.16"], "0.17.0", false),
        ("newest first, above", &["0.18", "0.16"], "0.19.0", true),
        ("numeric newest, not lexical", &["0.9", "0.10"], "0.10.1", false),
    ];
    let mut wrong = Vec::new();
    for &(name, lines, version, expected) in cases {
        let got = above_newest(lines, version);
        if got != expected {
            wrong.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
