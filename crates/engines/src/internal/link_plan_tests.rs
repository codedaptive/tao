// codechi:test zut
//! Unit tests for link_plan.rs: the entries taken in order, each skipped when held, empty, or under one already planned.

use crate::link_plan::link_plan;

#[test]
fn the_plan_keeps_each_entry_nothing_holds_or_shadows() {
    let cases: [(&str, &[&str], &[&str], &[&str], &[&str]); 9] = [
        ("a folder then a file under it", &["sub/", "sub/y.log"], &[], &[], &["sub"]),
        ("a sibling whose name starts the same", &["sub/", "subx"], &[], &[], &["sub", "subx"]),
        ("a held entry, then one under it", &["target/", "target/debug"], &[], &["target"], &["target/debug"]),
        ("a nested repository under an ignored folder", &["vendor/"], &["vendor/lib"], &[], &["vendor"]),
        ("a nested repository on its own", &["a.log"], &["deps/lib"], &[], &["a.log", "deps/lib"]),
        ("a duplicate", &["out/", "out"], &["out"], &[], &["out"]),
        ("order kept", &["z.log", "b/"], &["a"], &[], &["z.log", "b", "a"]),
        ("an entry empty once its slash is gone", &["/", "x"], &[], &[], &["x"]),
        ("a held nested entry", &[], &["deps/lib/"], &["deps/lib"], &[]),
    ];
    for (name, ignored, nested, held, want) in cases {
        let ignored: Vec<String> = ignored.iter().map(|entry| entry.to_string()).collect();
        let nested: Vec<String> = nested.iter().map(|entry| entry.to_string()).collect();
        let holds = |entry: &str| held.contains(&entry);
        assert_eq!(link_plan(&ignored, &nested, &holds), want, "{name}");
    }
}
