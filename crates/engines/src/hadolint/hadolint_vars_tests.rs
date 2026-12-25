// codechi:test zut

use super::hadolint_vars;
use std::ffi::OsString;

#[test]
fn hadolint_vars_picks_the_prefix() {
    let rows: [(&str, bool); 7] = [
        ("HADOLINT_IGNORE", true),
        ("HADOLINT_FOO", true),
        ("HADOLINT_", true),
        ("PATH", false),
        ("HADOLINT", false),
        ("hadolint_ignore", cfg!(windows)),
        ("XHADOLINT_IGNORE", false),
    ];
    for (name, kept) in rows {
        let got = hadolint_vars([OsString::from(name)]);
        let want: Vec<OsString> = if kept { vec![OsString::from(name)] } else { vec![] };
        assert_eq!(got, want, "{name}: kept should be {kept}");
    }
    let all = hadolint_vars(rows.map(|(name, _)| OsString::from(name)));
    let want: Vec<OsString> = rows.iter().filter(|(_, kept)| *kept).map(|(name, _)| OsString::from(name)).collect();
    assert_eq!(all, want);
}
