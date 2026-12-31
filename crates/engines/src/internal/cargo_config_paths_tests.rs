// codechi:test zut
use crate::cargo_config_paths::cargo_config_paths;
use crate::HOME_VAR;
use ports_fakes::FakeFiles;
use std::path::{Path, PathBuf};

#[test]
fn cargo_config_paths_cases() {
    type Vars = &'static [(&'static str, &'static str)];
    type Paths = &'static [&'static str];
    let rows: [(&str, Vars, &[u8], Paths, Paths); 7] = [
        ("nearest first, then CARGO_HOME", &[("CARGO_HOME", "/cargo")], b"",
            &["/cargo/config.toml", "/repo/.cargo/config.toml", "/repo/pkg/.cargo/config.toml"],
            &["/repo/pkg/.cargo/config.toml", "/repo/.cargo/config.toml", "/cargo/config.toml"]),
        ("config wins over config.toml", &[], b"",
            &["/repo/pkg/.cargo/config.toml", "/repo/pkg/.cargo/config"], &["/repo/pkg/.cargo/config"]),
        ("empty CARGO_HOME falls back to home", &[("CARGO_HOME", ""), (HOME_VAR, "/home")], b"",
            &["/home/.cargo/config.toml"], &["/home/.cargo/config.toml"]),
        ("relative CARGO_HOME joins cwd", &[("CARGO_HOME", "cargo")], b"",
            &["/repo/pkg/cargo/config.toml"], &["/repo/pkg/cargo/config.toml"]),
        ("CARGO_HOME replaces home", &[("CARGO_HOME", "/cargo"), (HOME_VAR, "/home")], b"",
            &["/home/.cargo/config.toml", "/cargo/config.toml"], &["/cargo/config.toml"]),
        ("unreadable config is still listed", &[], b"\xff\xfe",
            &["/repo/pkg/.cargo/config.toml"], &["/repo/pkg/.cargo/config.toml"]),
        ("nothing present", &[("CARGO_HOME", "/cargo")], b"", &[], &[]),
    ];
    for (name, vars, content, present, expected) in rows {
        let files = present.iter().fold(FakeFiles::new(), |files, path| files.with_file(path, content));
        let env = |name: &str| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        let found: Vec<_> = cargo_config_paths(Path::new("/repo/pkg"), &env, &files).collect();
        assert_eq!(found, expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}");
    }
}
