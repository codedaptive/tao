// codechi:test zut
use crate::reads_at::ReadsAt;
use crate::rule_reads::rule_reads;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, RuleFile};
use std::path::Path;

#[test]
fn rule_reads_discovers_engine_configs_without_explicit_config() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"hadolint\"\ncheck = \"DL3000\"\nfix = \"f\"\n";
    let mut file = RuleFile::parse(text, Path::new(".")).unwrap();
    let rule = &mut file.rules[0];
    let folder = Path::new(if cfg!(windows) { "C:/repo/pkg" } else { "/repo/pkg" });
    let top = folder.parent().unwrap();
    let outside = if cfg!(windows) { "C:/repo/mypy.ini" } else { "/repo/mypy.ini" };
    let rows = [
        (Engine::Hadolint, Some(folder.join(".hadolint.yaml")), vec![RelPath::new(".hadolint.yaml")]),
        (Engine::Hadolint, None, vec![]),
        (Engine::Mypy, Some(top.join("mypy.ini")), vec![RelPath::new(outside)]),
    ];
    for (engine, present, want) in rows {
        rule.engine = engine;
        let fs = match &present {
            Some(path) => FakeFiles::new().with_file(path, ""),
            None => FakeFiles::new(),
        };
        let at = ReadsAt { folder, top, files: &[], fs: &fs, env: &|_| None };
        assert_eq!(rule_reads(rule, &at), Ok(want), "{engine:?} {present:?}");
    }
}

#[test]
fn explicit_and_discovered_reads_are_sorted_and_unique() {
    let mut rule = rules::Rule::new("js", Engine::Eslint, "no-var");
    let folder = Path::new(if cfg!(windows) { "C:/repo" } else { "/repo" });
    let at = ReadsAt {
        folder, top: folder, files: &[], env: &|_| None,
        fs: &FakeFiles::new().with_file(folder.join("eslint-suppressions.json"), "").with_file(folder.join("own.js"), ""),
    };
    for (config, expected) in [
        ("own.js", vec![RelPath::new("eslint-suppressions.json"), RelPath::new("own.js")]),
        ("eslint-suppressions.json", vec![RelPath::new("eslint-suppressions.json")]),
    ] {
        rule.config = Some(config.into());
        assert_eq!(rule_reads(&rule, &at), Ok(expected), "{config}");
    }
}

#[test]
fn rule_reads_shellcheck_ignores_local_rc_and_sourced_files() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"shellcheck\"\ncheck = \"SC2086\"\nfix = \"f\"\n";
    let mut file = RuleFile::parse(text, Path::new(".")).unwrap();
    let rule = &mut file.rules[0];
    let folder = Path::new(if cfg!(windows) { "C:/repo/pkg" } else { "/repo/pkg" });
    let disk = [
        (".shellcheckrc", "disable=SC2086"),
        ("lib.sh", "value=hello"),
        ("checked.sh", "#!/bin/bash\nsource lib.sh\necho $value\n"),
        ("own.rc", "disable=SC1091"),
    ];
    let at = ReadsAt {
        folder, top: folder.parent().unwrap(), files: &[RelPath::new("checked.sh")],
        fs: &disk.into_iter().fold(FakeFiles::new(), |fs, (name, text)| fs.with_file(folder.join(name), text)),
        env: &|_| None,
    };
    for (config, want) in [(None, vec![]), (Some("own.rc"), vec![RelPath::new("own.rc")])] {
        rule.config = config.map(String::from);
        assert_eq!(rule_reads(rule, &at), Ok(want), "{config:?}");
    }
}

#[test]
fn only_existing_configs_outside_the_checked_set_are_listed() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"shellcheck\"\ncheck = \"SC2086\"\nfix = \"f\"\n";
    let mut file = RuleFile::parse(text, Path::new(".")).unwrap();
    let rule = &mut file.rules[0];
    let folder = Path::new(if cfg!(windows) { "C:/repo/pkg" } else { "/repo/pkg" });
    let outside = if cfg!(windows) { "C:/repo/x.toml" } else { "/repo/x.toml" };
    let unreadable = folder.join("bytes.toml");
    let why = format!("{}: cctao cannot read it: not UTF-8 text; exceptions go in the rule file", unreadable.display());
    let rows = [
        (Some("cfg.toml"), Ok(vec![RelPath::new("cfg.toml")])),
        (Some("absent"), Ok(vec![])),
        (Some("../x.toml"), Ok(vec![RelPath::new(outside)])),
        (Some("checked.sh"), Ok(vec![])),
        (None, Ok(vec![])),
        (Some("bytes.toml"), Err(why)),
    ];
    let at = ReadsAt {
        folder, top: folder.parent().unwrap(), files: &[RelPath::new("checked.sh")],
        fs: &FakeFiles::new().with_file(folder.join("cfg.toml"), "").with_file(outside, "").with_file(folder.join("checked.sh"), "")
            .with_file(&unreadable, b"\xff\xfe"),
        env: &|_| None,
    };
    for (config, want) in rows {
        rule.config = config.map(String::from);
        assert_eq!(rule_reads(rule, &at), want, "{config:?}");
    }
}

#[test]
fn rule_reads_explicit_config_nested_unreadable() {
    let mut rule = rules::Rule::new("r", Engine::ShellCheck, "SC2086");
    rule.config = Some("a/b/own.rc".into());
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.rc", b"\xff\xfe"), env: &|_| None,
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\a\b\own.rc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.rc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(rule_reads(&rule, &at), Err(expected.into()));
}
