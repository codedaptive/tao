// codechi:test zut
use super::read_overrides::read_overrides;
use crate::home_files::UserConfig;
use crate::refusal_overrides::RefusalOverrides;
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn read_overrides_without_home() {
    for (name, home) in [("unset", None), ("empty", Some(Path::new(""))), ("relative", Some(Path::new("relative/home")))] {
        let mut err = Vec::new();
        let result = read_overrides(&FakeFiles::new(), home, &Ok(UserConfig::default()), &[], &mut err);
        assert_eq!(result, Ok(RefusalOverrides::default()), "{name}");
        assert!(err.is_empty(), "{name}");
    }
}
