// codechi:test zut
use super::{declared_name_of, ResolveEntry};

#[test]
fn declared_name_of_cases() {
    for (to, path, want) in [
        (vec!["a/<name>.py".into()], "b/send.py", None),
        (vec!["a/<name>.py".into()], "a/send.py", Some("send")),
        (vec!["a/<name>.py".into()], "a/foo-bar.py", None),
        (vec!["a/<name>.py".into(), "a/foo-<name>.py".into()], "a/foo-bar.py", None),
        (vec!["a/send.py".into(), "a/<name>.py".into()], "a/send.py", Some("send")),
        (vec!["a/send.py".into()], "a/send.py", None),
        (vec![], "a/send.py", None),
    ] {
        let entry = ResolveEntry { number: 1, call: "host.<name>".into(), to };
        assert_eq!(declared_name_of(&entry, path).as_deref(), want, "{entry:?} {path}");
    }
}
