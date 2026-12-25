// codechi:test zut
use crate::refuse_unread::refuse_unread;
use crate::types::Stop;
use std::cell::RefCell;

#[test]
fn refuse_unread_cases() {
    for (label, recorded, want) in [
        ("nothing recorded", None, Ok(())),
        (
            "a recorded why",
            Some("/a: cctao cannot read it: permission denied"),
            Err(Stop::Failed { code: None, stderr: "/a: cctao cannot read it: permission denied".into() }),
        ),
    ] {
        let unread = RefCell::new(recorded.map(String::from));
        assert_eq!(refuse_unread(&unread), want, "{label}");
        assert_eq!(unread.into_inner(), None, "{label}");
    }
}
