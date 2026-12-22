// codechi:test rit
use crate::{test_json::to_json, Unverified};
use rules::RelPath;

#[test]
fn serializes_fields_in_order_with_optional_what() {
    for (what, expected) in [
        (Some("unwrap"), concat!(
            r#"{"rule":"no-unwrap","path":"src/a.rs","what":"unwrap","expires":"2026-12-31","#,
            r#""reason":"startup only","approved":"maintainer","why":"not signed"}"#
        )),
        (None, concat!(
            r#"{"rule":"no-unwrap","path":"src/a.rs","what":null,"expires":"2026-12-31","#,
            r#""reason":"startup only","approved":"maintainer","why":"not signed"}"#
        )),
    ] {
        let entry = Unverified {
            rule: "no-unwrap".into(), path: RelPath::new("src/a.rs"), what: what.map(str::to_string),
            expires: "2026-12-31".into(), reason: "startup only".into(),
            approved: "maintainer".into(), why: "not signed".into(),
        };
        assert_eq!(to_json(&entry), expected, "{what:?}");
    }
}
