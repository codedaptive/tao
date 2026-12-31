// codechi:test zut
use crate::cargo_audit::advisory_db;
use crate::cargo_inputs::cargo_inputs;
use crate::engine_reads::engine_reads;
use crate::hadolint::hadolint_vars;
use crate::reads_at::ReadsAt;
use crate::{EnvVars, HOME_VAR, READ_NAMES, READ_PREFIXES};
use ports_fakes::FakeFiles;
use rules::{RelPath, RuleFile};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

fn listed_vars(name: &str, value: &str) -> EnvVars {
    let env = [(name, value), ("UNLISTED_VAR", "noise"), ("PATH", "/bin"), ("PATHEXT", ".EXE")];
    EnvVars(env.into_iter()
        .filter(|(n, _)| READ_NAMES.contains(n) || READ_PREFIXES.iter().any(|prefix| n.starts_with(*prefix)))
        .map(|(n, v)| (n.into(), v.into()))
        .collect())
}

#[test]
fn caller_worker_settings_are_listed_and_match_by_platform() {
    let other_case = if cfg!(windows) { Some(OsStr::new("2")) } else { None };
    for name in ["CARGO_BUILD_JOBS", "MYPY_NUM_WORKERS", "PARALLEL_PROCESSOR_COUNT", "RAYON_NUM_THREADS", "GOMAXPROCS"] {
        let vars = listed_vars(name, "2");
        assert_eq!(vars.get(name), Some(OsStr::new("2")), "{name}");
        assert_eq!(vars.get(&name.to_ascii_lowercase()), other_case, "{name}");
    }
}

#[test]
fn each_adapter_finds_its_variable_in_the_listed_names() {
    let rows = [
        ("cargo-audit", "vulnerability", "CARGO_HOME", "/cargo", "/cargo/audit.toml"),
        ("cargo-audit", "vulnerability", HOME_VAR, "/home", "/home/.cargo/audit.toml"),
        ("cargo_inputs", "", "CARGO_HOME", "/cargo", "/cargo/config.toml"),
        ("cargo_inputs", "", HOME_VAR, "/home", "/home/.cargo/config.toml"),
        ("git", "test_ratio", "GIT_CONFIG_SYSTEM", "/custom/system", "/custom/system"),
        ("git", "test_ratio", "GIT_CONFIG_NOSYSTEM", "1", "/etc/gitconfig"),
        ("git", "test_ratio", "GIT_CONFIG_GLOBAL", "/custom/global", "/custom/global"),
        ("git", "test_ratio", "XDG_CONFIG_HOME", "/xdg", "/xdg/git/config"),
        ("git", "test_ratio", HOME_VAR, "/home", "/home/.gitconfig"),
        ("golangci-lint", "govet", HOME_VAR, "/home", "/home/.golangci.yml"),
        ("pylint", "C0114", "PYLINTRC", "/custom/python", "/custom/python"),
        ("pylint", "C0114", "HOME", "/home", "/home/.pylintrc"),
        ("rubocop", "Lint/UselessAssignment", "HOME", "/home", "/home/.rubocop.yml"),
        ("rubocop", "Lint/UselessAssignment", "XDG_CONFIG_HOME", "/xdg", "/xdg/rubocop/config.yml"),
        ("stylelint", "color-no-invalid-hex", "HOME", "/home", if cfg!(target_os = "macos") {
            "/home/Library/Preferences/stylelint/config"
        } else {
            "/home/.config/stylelint/config"
        }),
        ("stylelint", "color-no-invalid-hex", "XDG_CONFIG_HOME", "/xdg", "/xdg/stylelint/config"),
        ("clippy", "clippy::excessive_nesting", "CLIPPY_CONF_DIR", "/custom", "/custom/clippy.toml"),
    ];
    let mut failures = Vec::new();
    for (engine, check, name, value, path) in rows {
        if engine == "stylelint" && (cfg!(windows) || (cfg!(target_os = "macos") && name == "XDG_CONFIG_HOME")) {
            continue;
        }
        let vars = listed_vars(name, value);
        let at = ReadsAt {
            folder: Path::new("/repo/pkg"),
            top: Path::new("/repo"),
            files: &[RelPath::new("a.css")],
            fs: &FakeFiles::new().with_file("/repo/pkg/Cargo.toml", "").with_file(path, "x"),
            env: &|n| vars.get(n).and_then(|v| v.to_str()).map(String::from),
        };
        let reads = if engine == "cargo_inputs" {
            cargo_inputs(&at, at.folder, &[])
        } else {
            let text = format!("version = 1\n[[rule]]\nid = 'a'\nengine = '{engine}'\ncheck = '{check}'\nfix = 'f'\n");
            let rule = &RuleFile::parse(&text, Path::new(".")).unwrap().rules[0];
            engine_reads(rule, &at)
        }
        .unwrap();
        let expected = name != "GIT_CONFIG_NOSYSTEM";
        if reads.contains(&PathBuf::from(path)) != expected {
            failures.push(format!("{engine} {name}: expected {path} present={expected}, got {reads:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let vars = listed_vars("CARGO_HOME", "/cargo");
    assert_eq!(advisory_db(HOME_VAR, |n| vars.get(n).map(OsStr::to_os_string)),
        Ok(PathBuf::from("/cargo/advisory-db")), "cargo-audit advisory database: CARGO_HOME");
    let vars = listed_vars("HADOLINT_IGNORE", "DL3000");
    assert_eq!(vars.iter().count(), 1, "PATH, PATHEXT and unlisted names must stay out");
    assert_eq!(hadolint_vars(vars.iter().map(|(n, _)| n.to_os_string())),
        [OsString::from("HADOLINT_IGNORE")], "hadolint: HADOLINT_IGNORE");
    assert_eq!(READ_PREFIXES, &["HADOLINT_"]);
    for name in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"] {
        assert!(READ_NAMES.contains(&name), "missing platform variable {name}");
    }
}
