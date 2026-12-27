// codechi:test zut
use super::stylelint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

const NOT_TEXT: &str = "not text";

type Row<'a> = (Option<&'a str>, &'a [(&'a str, &'a str)], Result<&'a [&'a str], &'a str>);

#[test]
fn stylelint_reads_lists_applicable_configs() {
    let text = |paths: &[PathBuf]| paths.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
    if !cfg!(target_os = "macos") {
        let config = if cfg!(windows) {
            "/h/AppData/Roaming/stylelint/Config/config.json"
        } else {
            "/h/.config/stylelint/config.json"
        };
        let expected = if cfg!(windows) {
            Path::new("/h").join("AppData").join("Roaming").join("stylelint").join("Config").join("config.json")
        } else {
            PathBuf::from(config)
        };
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a.css")],
            fs: &FakeFiles::new().with_file(config, "{}"),
            env: &|key| (key == "HOME").then(|| "/h".into()),
        };
        let rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
        assert_eq!(stylelint_reads(&rule, &at).map(|paths| text(&paths)), Ok(text(&[expected])), "HOME only");
    }
    let global = if cfg!(target_os = "macos") {
        "/h/Library/Preferences/stylelint/config.json"
    } else if cfg!(windows) {
        "/a/stylelint/Config/config.json"
    } else {
        "/x/stylelint/config.json"
    };
    let global_only = [global];
    let rows: &[Row] = &[
        (None, &[], Ok(&[])),
        (Some("missing"), &[("/h/r/app/.stylelintrc", "{}")], Ok(&[])),
        (
            Some("unreadable"),
            &[("/h/r/app/unreadable", NOT_TEXT), ("/h/r/app/.stylelintrc", "{}")],
            Err("/h/r/app/unreadable: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            None,
            &[("/h/r/app/.stylelintrc", NOT_TEXT), ("/h/r/stylelint.config.mjs", "export default {}")],
            Err("/h/r/app/.stylelintrc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            None,
            &[("/h/r/stylelint.config.mjs", "export default {}"), ("/h/r/app/sub/.stylelintrc", "{}")],
            Ok(&["/h/r/app/sub/.stylelintrc", "/h/r/stylelint.config.mjs"]),
        ),
        (None, &[("/.stylelintrc", "{}"), (global, "{}")], Ok(&global_only)),
        (None, &[("/h/.stylelintrc.cjs", "module.exports = {}"), (global, "{}")], Ok(&["/h/.stylelintrc.cjs"])),
        (
            None,
            &[("/h/r/.config/stylelintrc.yml", "rules: {}"), ("/h/r/app/sub/.stylelintrc", "{}")],
            Ok(&["/h/r/.config/stylelintrc.yml", "/h/r/app/sub/.stylelintrc"]),
        ),
        (
            None,
            &[("/h/r/app/package.json", r#"{"stylelint":{}}"#), ("/h/r/app/.stylelintrc", "{}")],
            Ok(&["/h/r/app/package.json"]),
        ),
        (
            None,
            &[("/h/r/app/package.json", "{}"), ("/h/r/app/.stylelintrc", " "), ("/h/r/stylelint.config.mjs", "export default {}")],
            Ok(&["/h/r/stylelint.config.mjs"]),
        ),
        (Some("own"), &[("/h/r/app/own", "{}"), ("/h/r/app/.stylelintrc", "{}")], Ok(&["/h/r/app/own"])),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
        rule.config = config.map(String::from);
        let fs = present.iter().fold(FakeFiles::new(), |fs, &(path, text)| {
            fs.with_file(path, if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() })
        });
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.css"), RelPath::new("sub/b.css")],
            fs: &fs,
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                "APPDATA" => Some("/a".into()),
                _ => None,
            },
        };
        let expected = expected.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
        assert_eq!(stylelint_reads(&rule, &at).map_err(|why| why.replace('\\', "/")), expected, "{present:?}");
    }
    let check_text = |label: &str, present: &str, body: &str, expected: PathBuf| {
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a.css")],
            fs: &FakeFiles::new().with_file(present, body),
            env: &|key| (key == "HOME").then(|| "/h".into()),
        };
        let got = stylelint_reads(&Rule::new("r", Engine::Stylelint, "color-no-invalid-hex"), &at);
        assert_eq!(got.map(|paths| text(&paths)), Ok(text(&[expected])), "{label}");
    };
    if cfg!(windows) {
        check_text(
            "Windows separators: .config name, stylelint_reads.rs:66",
            "/h/r/.config/stylelintrc.yml",
            "rules: {}",
            Path::new("/h/r").join(".config").join("stylelintrc.yml"),
        );
    }
}

#[test]
fn stylelint_reads_nested_unreadable_two_deep() {
    let rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a/b/c.css")],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/.stylelintrc", b"\xff\xfe"),
        env: &|key| (key == "HOME").then(|| "/h".into()),
    };
    let expected = if cfg!(windows) {
        "/h/r/app\\a\\b\\.stylelintrc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/.stylelintrc: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(stylelint_reads(&rule, &at), Err(expected.to_string()));
}

#[test]
fn stylelint_reads_explicit_config_nested_unreadable() {
    let mut rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
    rule.config = Some(String::from("a/b/own.yml"));
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a/b/c.css")],
        fs: &FakeFiles::new().with_file("/h/r/app/a/b/own.yml", b"\xff\xfe"),
        env: &|key| (key == "HOME").then(|| "/h".into()),
    };
    let expected = if cfg!(windows) {
        "/h/r/app\\a\\b\\own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/a/b/own.yml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(stylelint_reads(&rule, &at), Err(expected.to_string()));
}

#[test]
fn stylelint_reads_global_nested_unreadable() {
    let rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
    let at = ReadsAt {
        folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a.css")],
        fs: &FakeFiles::new().with_file("/h/r/app/u/h/stylelint/Config/config.json", b"\xff\xfe")
            .with_file("/h/r/app/u/h/stylelint/config.json", b"\xff\xfe")
            .with_file("/h/Library/Preferences/stylelint/config.json", b"\xff\xfe"),
        env: &|key| match key {
            "HOME" => Some("/h".into()),
            "APPDATA" | "XDG_CONFIG_HOME" => Some("u/h".into()),
            _ => None,
        },
    };
    let expected = if cfg!(windows) {
        r"/h/r/app\u\h\stylelint\Config\config.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else if cfg!(target_os = "macos") {
        "/h/Library/Preferences/stylelint/config.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/h/r/app/u/h/stylelint/config.json: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    assert_eq!(stylelint_reads(&rule, &at), Err(expected.into()));
}
