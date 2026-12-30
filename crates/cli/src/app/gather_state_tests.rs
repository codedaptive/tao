// codechi:test zut
use super::gather_state::gather_state;
use std::path::Path;

#[test]
fn absent_home() {
    for (name, home) in [("unset", None), ("empty", Some(Path::new("")))] {
        let facts = gather_state(home, &ports_fakes::FakeFiles::new(), None, Ok(Default::default()));
        assert!(facts.kept.is_none(), "{name}");
    }
}
