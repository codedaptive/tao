// codechi:test zut
use super::{read_user_config, ConfigSelection, ConfigSource, UserConfig};

#[test]
fn read_user_config_without_a_selection_gives_the_defaults() {
    assert_eq!(read_user_config(None), Ok(UserConfig { savings_line: None, state: true, ..UserConfig::default() }));
}

#[test]
fn read_user_config_reads_no_file_for_a_missing_or_failed_selection() {
    let selection = |source| ConfigSelection { path: "/h/.code-chi/cctao.toml".into(), source };
    assert_eq!(read_user_config(Some(&selection(Ok(ConfigSource::Missing)))), Ok(UserConfig::default()));
    assert_eq!(
        read_user_config(Some(&selection(Err("lookup failed".to_string())))),
        Err("lookup failed".to_string())
    );
}
