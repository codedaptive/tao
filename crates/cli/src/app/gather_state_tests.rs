// codechi:test zut
use super::gather_state::gather_state;
use std::path::Path;

#[test]
fn absent_home() {
    for (name, home) in [("unset", None), ("empty", Some(Path::new("")))] {
        assert!(gather_state(home, &ports_fakes::FakeFiles::new(), &Ok(crate::refusal_overrides::RefusalOverrides::default())).kept.is_none(), "{name}");
    }
}
