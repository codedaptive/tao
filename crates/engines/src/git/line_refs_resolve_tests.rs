// codechi:test rit
use super::line_refs_resolve;
use rules::RelPath;

#[test]
fn resolves_in_precedence_order_without_leaving_the_folder() {
    let listed = ["y/a/b.rs", "x/a/b.rs", "x/a/b.rs", "x/root.rs", "root.rs", "x/only.rs", "a/z.rs", "x/a/z.rs"]
        .map(|path| RelPath::new(path));
    for (citing, path, expected) in [
        ("x/doc.md", "./root.rs", vec!["x/root.rs"]),
        ("x/doc.md", "./a//./b.rs", vec!["x/a/b.rs"]),
        ("doc.md", "./a/b.rs", vec![]),
        ("x/doc.md", "../root.rs", vec!["root.rs"]),
        ("x/doc.md", "../only.rs", vec![]),
        ("x/doc.md", "../../root.rs", vec![]),
        ("x/doc.md", "a/z.rs", vec!["a/z.rs"]),
        ("x/doc.md", "a/b.rs", vec!["x/a/b.rs"]),
        ("doc.md", "a/b.rs", vec!["x/a/b.rs", "y/a/b.rs"]),
        ("doc.md", "a/tmp/../b.rs", vec!["x/a/b.rs", "y/a/b.rs"]),
        ("doc.md", "missing/b.rs", vec![]),
        ("x/doc.md", "root.rs", vec!["root.rs", "x/root.rs"]),
        ("doc.md", "b.rs", vec!["x/a/b.rs", "y/a/b.rs"]),
        ("doc.md", "oot.rs", vec![]),
    ] {
        let files = line_refs_resolve(path, &RelPath::new(citing), &listed);
        assert_eq!(files.iter().map(RelPath::as_str).collect::<Vec<_>>(), expected, "{citing}: {path}");
    }
}
