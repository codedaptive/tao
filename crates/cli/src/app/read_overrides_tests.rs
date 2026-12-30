// codechi:test zut
use super::read_overrides::read_overrides;
use crate::home_files::UserConfig;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn read_overrides_without_home() {
    for (name, home) in [("unset", None), ("empty", Some(Path::new(""))), ("relative", Some(Path::new("relative/home")))] {
        let mut err = Vec::new();
        let (selection, config) = read_overrides(&FakeFiles::new(), home, &[], &mut err);
        assert!(selection.is_none(), "{name}");
        assert_eq!(config, Ok(UserConfig::default()), "{name}");
        assert!(err.is_empty(), "{name}");
    }
}
