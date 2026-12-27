use super::version_line::version_line;

#[test]
fn reads_cctao_version_and_commit_from_first_nonempty_line() {
    let expected = Some(("1.2.0", "5d9351701d3c"));
    for (printed, parsed) in [
        ("cctao 1.2.0 (5d9351701d3c)", expected),
        ("cctao 1.2.0 (5d9351701d3c)\n", expected),
        ("\n cctao 1.2.0 (5d9351701d3c) extra (text)", expected),
        ("cctao 1.2.0 (5d9351701d3c", None),
        ("other 1.2.0 (5d9351701d3c)", None),
        ("", None),
    ] {
        assert_eq!(version_line(printed), parsed.map(|(v, c)| (v.to_owned(), c.to_owned())), "{printed:?}");
    }
}
