// codechi:test zut
use super::line_of;

#[test]
fn line_of_cases() {
    for (input, expected) in [
        ("x:y:3:4: [warning] a (b) (c-1)", Some(("x:y", 3, 4, "a (b)", "c-1"))),
        ("x:3:4: [info] a (b)", None),
        ("x:3:4: [warning] a ()", None),
        ("x:3:4: [warning] a (C_1)", None),
        ("x:3:z: [warning] a (b)", None),
        ("x:3:4 [warning] a (b)", None),
    ] {
        let actual = line_of(input).map(|f| (f.path, f.line, f.col, f.what, f.rule));
        assert_eq!(actual, expected, "{input}");
    }
}
