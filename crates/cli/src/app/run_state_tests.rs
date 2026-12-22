// codechi:test zut
use super::run_state::run_state;
use crate::args::StateArgs;
use std::path::Path;

#[test]
fn switch_requires_home() {
    for (case, home) in [("missing", None), ("empty", Some(Path::new("")))] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_state(&StateArgs::Set { on: true }, home, &ports_fakes::FakeFiles::new(), &mut out, &mut err), 2, "{case}");
        assert!(out.is_empty(), "{case}");
        assert!(String::from_utf8(err).unwrap().contains("next:"), "{case}");
    }
}
