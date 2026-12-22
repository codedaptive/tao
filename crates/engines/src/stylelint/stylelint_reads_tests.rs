// codechi:test zut
use super::stylelint_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn stylelint_reads_lists_applicable_configs() {
    let global = if cfg!(target_os = "macos") {
        "/h/Library/Preferences/stylelint/config.json"
    } else if cfg!(windows) {
        "/a/stylelint/Config/config.json"
    } else {
        "/x/stylelint/config.json"
    };
    let rows: &[(Option<&str>, &[(&str, &str)], &[&str])] = &[
        (None, &[], &[]),
        (None, &[("/.stylelintrc", "{}"), (global, "{}")], &[global]),
        (None, &[("/h/.stylelintrc.cjs", "module.exports = {}"), (global, "{}")], &["/h/.stylelintrc.cjs"]),
        (
            None,
            &[("/h/r/.config/stylelintrc.yml", "rules: {}"), ("/h/r/app/sub/.stylelintrc", "{}")],
            &["/h/r/.config/stylelintrc.yml", "/h/r/app/sub/.stylelintrc"],
        ),
        (
            None,
            &[("/h/r/app/package.json", r#"{"stylelint":{}}"#), ("/h/r/app/.stylelintrc", "{}")],
            &["/h/r/app/package.json"],
        ),
        (
            None,
            &[("/h/r/app/package.json", "{}"), ("/h/r/app/.stylelintrc", " "), ("/h/r/stylelint.config.mjs", "export default {}")],
            &["/h/r/stylelint.config.mjs"],
        ),
        (Some("own"), &[("/h/r/app/own", "{}"), ("/h/r/app/.stylelintrc", "{}")], &["/h/r/app/own"]),
    ];
    for &(config, present, expected) in rows {
        let mut rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.css"), RelPath::new("sub/b.css")],
            read: &|path| present.iter().find(|(file, _)| Path::new(file) == path).map(|(_, text)| text.to_string()),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                "APPDATA" => Some("/a".into()),
                _ => None,
            },
        };
        assert_eq!(stylelint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
