// codechi:test zut
//! ZUT for read_user_config that needs no disk: an absent or empty home folder gives the defaults before any read.

use super::{read_user_config, UserConfig};
use std::path::Path;

#[test]
fn read_user_config_without_a_home_folder_gives_the_defaults() {
    for (name, home) in [("absent", None), ("empty", Some(Path::new("")))] {
        assert_eq!(read_user_config(home), Ok(UserConfig { savings_line: None, state: true, ..UserConfig::default() }), "{name}");
    }
}
