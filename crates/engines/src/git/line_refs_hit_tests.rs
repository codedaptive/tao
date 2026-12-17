// codechi:test zut
use super::{line_refs_hit, LineRef};
use crate::types::Hit;
use rules::RelPath;

#[test]
fn reports_the_first_reason_at_the_citation() {
    let citing = RelPath::new("doc.md");
    let files = [(RelPath::new("x/a.rs"), 1), (RelPath::new("y/a.rs"), 5)];
    for (text, first, last, count, message) in [
        ("a.rs:0", 0, None, 0, Some("a.rs:0: no file matches a.rs")),
        ("a.rs:0-7", 0, Some(7), 1, Some("a.rs:0-7: line 0 names no line")),
        ("a.rs:5-2", 5, Some(2), 1, Some("a.rs:5-2: the range runs backwards")),
        ("a.rs:2", 2, None, 1, Some("a.rs:2: past the end of x/a.rs (1 lines)")),
        ("a.rs:1-6", 1, Some(6), 2, Some("a.rs:1-6: past the end of every file it can mean (2 files)")),
        ("a.rs:1", 1, None, 1, None),
        ("a.rs:2-5", 2, Some(5), 2, None),
    ] {
        let reference = LineRef { text: text.into(), path: "a.rs".into(), first, last };
        let want = message.map(|what| Hit { path: RelPath::new("doc.md"), line: Some(7), col: None, what: what.into() });
        assert_eq!(line_refs_hit(&citing, 7, &reference, &files[..count]), want, "{text}");
    }
}
