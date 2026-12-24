// codechi:test zut
use super::Pick;

#[test]
fn pick_flag_rows() {
    let but = Pick::ArgBut { flag: "--force-warn=", but: "warnings", but_flag: "--warn=" };
    let rows = [
        ("arg", Pick::Arg("--select="), "E711", Some("--select=")),
        ("another check", but, "dead_code", Some("--force-warn=")),
        ("the but check", but, "warnings", Some("--warn=")),
        ("a longer name", but, "warnings_x", Some("--force-warn=")),
        ("a prefix", but, "warning", Some("--force-warn=")),
        ("another case", but, "Warnings", Some("--force-warn=")),
        ("file", Pick::File("--rule"), "a.yml", None),
        ("none", Pick::None, "slop", None),
    ];
    for (name, pick, check, want) in rows {
        assert_eq!(pick.flag(check), want, "{name}");
    }
}
