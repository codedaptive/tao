// codechi:test zut
use super::{resolve_entries, ResolveEntry};
use crate::types::Stop;

#[test]
fn resolve_entries_cases() {
    let absent = Stop::NoFiles { why: "cfg declares no resolve entries".into() };
    let failure = |why: &str| Stop::Failed { code: None, stderr: why.into() };
    for (text, want) in [
        (None, absent.clone()),
        (Some("{}"), absent.clone()),
        (Some(r#"{"resolve":[]}"#), absent),
        (Some("!"), failure("resolve config cfg is not JSON: expected value at line 1 column 1")),
        (Some("[]"), failure("resolve config cfg is not a JSON object")),
        (Some(r#"{"resolve":null}"#), failure("resolve config cfg: resolve is not a list")),
    ] {
        assert_eq!(resolve_entries("cfg", text), Err(want), "{text:?}");
    }
    let text = r#"{"resolve":[
        {}, null, {"language":"rust"}, {"language":7},
        {"language":"python","call":"host.die"},
        {"language":"python","call":"1host.<name>"},
        {"language":"python","call":"host.<name>","to":[]},
        {"language":"python","call":"host.<name>","to":["<name>","foo"]},
        {"language":"python","call":"host.<name>","to":["<name><name>"]},
        {"language":"python","call":"host.<name>","to":[3]},
        {"language":"python","call":"host.<name>","to":["a/<name>.py","b/<name>.py"]},
        {"language":"python"},
        {"language":"python","call":2},
        {"language":"python","call":"host.<name>"},
        {"language":"python","call":"host.<name>","to":"<name>"}
    ]}"#;
    assert_eq!(resolve_entries("cfg", Some(text)), Ok(vec![
        Err("resolve entry 1: language (none) is not python; Ting skips it".into()),
        Err("resolve entry 2: language (none) is not python; Ting skips it".into()),
        Err("resolve entry 3: language rust is not python; Ting skips it".into()),
        Err("resolve entry 4: language 7 is not python; Ting skips it".into()),
        Err("resolve entry 5: call is not <word>.<name>; Ting skips it".into()),
        Err("resolve entry 6: call is not <word>.<name>; Ting skips it".into()),
        Err("resolve entry 7: to is not a list of globs holding <name>; Ting skips it".into()),
        Err("resolve entry 8: to is not a list of globs holding <name>; Ting skips it".into()),
        Err("resolve entry 9: to is not a list of globs holding <name>; Ting skips it".into()),
        Err("resolve entry 10: to is not a list of globs holding <name>; Ting skips it".into()),
        Ok(ResolveEntry { number: 11, call: "host.<name>".into(), to: vec!["a/<name>.py".into(), "b/<name>.py".into()] }),
        Err("resolve entry 12: call is not <word>.<name>; Ting skips it".into()),
        Err("resolve entry 13: call is not <word>.<name>; Ting skips it".into()),
        Err("resolve entry 14: to is not a list of globs holding <name>; Ting skips it".into()),
        Err("resolve entry 15: to is not a list of globs holding <name>; Ting skips it".into()),
    ]));
}
