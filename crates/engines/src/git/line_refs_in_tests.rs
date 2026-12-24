// codechi:test zut
use super::{line_refs_in, line_refs_pattern, LineRef};

#[test]
fn reads_every_reference_in_order_as_written() {
    let pattern = line_refs_pattern(&["rs".into(), "md".into(), "d.ts".into()]);
    let one = ("a.rs:3", "a.rs", 3, None);
    for (line, rows) in [
        ("see a.rs:3", vec![one]),
        ("a.rs:3-5", vec![("a.rs:3-5", "a.rs", 3, Some(5))]),
        ("localhost:8080", vec![]),
        ("v1.2:3", vec![]),
        ("c++/x.rs:3", vec![("c++/x.rs:3", "c++/x.rs", 3, None)]),
        ("(src/a.rs:12)", vec![("src/a.rs:12", "src/a.rs", 12, None)]),
        ("a.rs:0", vec![("a.rs:0", "a.rs", 0, None)]),
        ("a.rs:5-2", vec![("a.rs:5-2", "a.rs", 5, Some(2))]),
        ("a.rs:3 b.md:4", vec![one, ("b.md:4", "b.md", 4, None)]),
        ("a.rsx:3", vec![]),
        ("x.d.ts:4", vec![("x.d.ts:4", "x.d.ts", 4, None)]),
        ("a.rs:", vec![]),
        ("a.rs:x3", vec![]),
        ("a.rs:\u{0663}", vec![]),
        ("a.rs:3-", vec![one]),
        ("—a.rs:003", vec![("a.rs:003", "a.rs", 3, None)]),
        ("a.rs:18446744073709551616-18446744073709551617",
            vec![("a.rs:18446744073709551616-18446744073709551617", "a.rs", u64::MAX, Some(u64::MAX))]),
    ] {
        let expected: Vec<_> = rows.into_iter().map(|(text, path, first, last)| LineRef {
            text: text.into(), path: path.into(), first, last,
        }).collect();
        assert_eq!(line_refs_in(line, &pattern), expected, "{line}");
    }
}
