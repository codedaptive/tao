// codechi:test zit
use super::home::Home;
use crate::{app::gather_log_facts::log_facts, output::Seen};
use std::fs;

#[test]
fn last_nonblank_record() {
    let home = Home::new();
    let dir = home.0.join("state");
    fs::create_dir(&dir).unwrap();
    let log = dir.join("log");
    let read = || log_facts(&home.0, &["state"], &log);
    assert_eq!(read(), Seen::Missing, "missing");
    fs::write(&log, [255]).unwrap();
    assert!(matches!(read(), Seen::NotRead(_)), "invalid UTF-8");
    for (label, text, lines, last) in [
        ("empty", "", 0, None), ("blank", " \n", 1, None),
        ("broken tail", "{\"time\":\"a\",\"folder\":\"b\"}\n{", 2, None),
        ("missing time", r#"{"folder":"b"}"#, 1, None),
        ("missing folder", r#"{"time":"a"}"#, 1, None),
        ("numeric time", r#"{"time":1,"folder":"b"}"#, 1, None),
        ("numeric folder", r#"{"time":"a","folder":1}"#, 1, None),
        ("blank tail", "{\"time\":\"a\",\"folder\":\"b\"}\n \n", 2, Some(("a", "b"))),
    ] {
        fs::write(&log, text).unwrap();
        let Seen::Read(facts) = read() else { panic!("{label}") };
        assert_eq!(facts.lines, lines, "{label}");
        assert_eq!(facts.last.as_ref().map(|l| (l.time.as_str(), l.folder.as_str())), last, "{label}");
        assert_eq!(facts.older, Seen::Missing, "{label}");
    }
    fs::create_dir(dir.join("log.1")).unwrap();
    assert!(matches!(read(), Seen::Read(f) if matches!(f.older, Seen::NotRead(_))), "older directory");
}
