// codechi:test rit
//! Unit test for co_change_hit.rs: the finding when files matching `changed` in the rule's scope changed and none
//! matching `with` did, and none otherwise. Every expected text is written out from the contract.

use super::{co_change_hit, read_co_change};
use crate::types::Hit;
use rules::{RelPath, Rule, RuleFile};
use serde_json::{json, Value};
use std::path::Path;

/// A rule whose scope is src/** and docs/**.
fn rule() -> Rule {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"co_change\"\nfix = \"f\"\npaths = [\"src/**\", \"docs/**\"]\nparams = { changed = [\"**/*.rs\"], with = [\"docs/INTERFACE.md\"] }\n";
    RuleFile::parse(text, Path::new("/no/such/engines-zut-git-folder")).unwrap().rules.remove(0)
}

fn hit(path: &str, line: Option<u32>, what: &str) -> Option<Hit> {
    Some(Hit { path: RelPath::new(path), line, col: None, what: what.to_string() })
}

#[test]
fn co_change_hit_finds_a_change_that_missed_its_with_files() {
    let doc = &["docs/INTERFACE.md"][..];
    let rows: [(&str, &[&str], &[(&str, Option<u32>)], Option<Hit>); 10] = [
        (
            "one A file with a line",
            doc,
            &[("docs/SPEC.md", Some(1)), ("src/lib.rs", Some(3))],
            hit("src/lib.rs", Some(3), "1 file(s) matching changed changed since the base (src/lib.rs), and no file matching with did (docs/INTERFACE.md)"),
        ),
        (
            "an A file with no line",
            doc,
            &[("src/gone.rs", None)],
            hit("src/gone.rs", None, "1 file(s) matching changed changed since the base (src/gone.rs), and no file matching with did (docs/INTERFACE.md)"),
        ),
        (
            "two A files",
            doc,
            &[("src/lib.rs", Some(7)), ("src/main.rs", Some(2))],
            hit("src/lib.rs", Some(7), "2 file(s) matching changed changed since the base (src/lib.rs and 1 more), and no file matching with did (docs/INTERFACE.md)"),
        ),
        (
            "three A files",
            doc,
            &[("docs/a.md", Some(1)), ("src/a.rs", None), ("src/b.rs", Some(2)), ("src/c.rs", Some(5))],
            hit("src/a.rs", None, "3 file(s) matching changed changed since the base (src/a.rs and 2 more), and no file matching with did (docs/INTERFACE.md)"),
        ),
        ("B present", doc, &[("docs/INTERFACE.md", Some(1)), ("src/lib.rs", Some(1))], None),
        ("B outside the rule's scope", &["notes/*.md"], &[("notes/a.md", None), ("src/lib.rs", Some(1))], None),
        (
            "an A-glob file outside the rule's scope is not A",
            doc,
            &[("lib/x.rs", Some(4)), ("src/lib.rs", Some(9))],
            hit("src/lib.rs", Some(9), "1 file(s) matching changed changed since the base (src/lib.rs), and no file matching with did (docs/INTERFACE.md)"),
        ),
        ("only A-glob files outside the rule's scope", doc, &[("lib/x.rs", Some(4))], None),
        ("A empty", doc, &[("docs/SPEC.md", Some(1)), ("README.md", Some(2))], None),
        (
            "two with globs",
            &["docs/INTERFACE.md", "docs/SPEC.md"],
            &[("src/lib.rs", Some(1))],
            hit("src/lib.rs", Some(1), "1 file(s) matching changed changed since the base (src/lib.rs), and no file matching with did (docs/INTERFACE.md, docs/SPEC.md)"),
        ),
    ];
    for (name, with, files, want) in rows {
        let Value::Object(params) = json!({"changed": ["**/*.rs"], "with": with}) else { panic!("not an object") };
        let co = read_co_change(&params).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let files: Vec<(RelPath, Option<u32>)> = files.iter().map(|(path, line)| (RelPath::new(path), *line)).collect();
        assert_eq!(co_change_hit(&rule(), &co, &files), want, "{name}");
    }
}
