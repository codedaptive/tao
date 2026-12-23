// codechi:test zut
use super::{declared_name_hits, NamedMatch, ResolveEntry};
use crate::Hit;
use rules::RelPath;

#[test]
fn declared_name_cases() {
    let entry = ResolveEntry {
        number: 2,
        call: "host.<name>".into(),
        to: vec!["a/<name>.py".into(), "**/<name>.py".into()],
    };
    let a = RelPath::new("a/die.py");
    let b = RelPath::new("b/die.py");
    let function = |path: &RelPath, line, name: &str| NamedMatch { path: path.clone(), line, name: name.into() };
    let hit = |path: &RelPath, line, what: &str| Hit { path: path.clone(), line, col: None, what: what.into() };
    let missing = hit(&a, None, "resolve entry 2 (host.<name>) declares die here, but the file defines no module-level function");
    let duplicate_a = hit(&a, None, "resolve entry 2 (host.<name>) declares die in 2 files (b/die.py); Ting binds none of them");
    let duplicate_b = hit(&b, None, "resolve entry 2 (host.<name>) declares die in 2 files (a/die.py); Ting binds none of them");
    for (files, functions, want) in [
        (vec![a.clone()], vec![function(&a, 4, "die")], vec![]),
        (vec![a.clone()], vec![function(&a, 8, "helper"), function(&a, 3, "die")],
            vec![hit(&a, Some(3), "resolve entry 2 (host.<name>) declares die here, but the file defines die, helper")]),
        (vec![a.clone()], vec![function(&a, 7, "other")],
            vec![hit(&a, Some(7), "resolve entry 2 (host.<name>) declares die here, but the file defines other")]),
        (vec![a.clone()], vec![], vec![missing.clone()]),
        (vec![RelPath::new("a/not-valid.py")], vec![], vec![]),
        (vec![RelPath::new("a/die.txt")], vec![function(&a, 1, "other")], vec![]),
        (vec![a.clone()], vec![function(&a, 1, "die"), function(&a, 2, "die")],
            vec![hit(&a, Some(1), "resolve entry 2 (host.<name>) declares die here, but the file defines die, die")]),
        (vec![b.clone(), a.clone()], vec![function(&a, 1, "die"), function(&b, 2, "die")],
            vec![duplicate_b.clone(), duplicate_a.clone()]),
        (vec![a.clone(), b.clone()], vec![function(&b, 2, "die")], vec![missing, duplicate_a, duplicate_b]),
    ] {
        assert_eq!(declared_name_hits(&entry, &files, &functions), want, "{files:?} {functions:?}");
    }
}
