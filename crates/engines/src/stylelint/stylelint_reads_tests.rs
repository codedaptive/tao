// codechi:test zut
use super::stylelint_reads;
use crate::reads_at::ReadsAt;
use ports_fakes::FakeFiles;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn stylelint_reads_lists_applicable_configs() {
    #[cfg(not(target_os = "macos"))]
    {
        #[cfg(windows)]
        let config = "/h/AppData/Roaming/stylelint/Config/config.json";
        #[cfg(not(windows))]
        let config = "/h/.config/stylelint/config.json";
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"), files: &[RelPath::new("a.css")],
            fs: &FakeFiles::new().with_file(config, "{}"),
            env: &|key| (key == "HOME").then(|| "/h".into()),
        };
        let rule = Rule::new("r", Engine::Stylelint, "color-no-invalid-hex");
        assert_eq!(stylelint_reads(&rule, &at), [PathBuf::from(config)], "HOME only");
    }
    let global = if cfg!(target_os = "macos") {
        "/h/Library/Preferences/stylelint/config.json"
    } else if cfg!(windows) {
        "/a/stylelint/Config/config.json"
    } else {
        "/x/stylelint/config.json"
    };
    let rows: &[(Option<&str>, &[(&str, &str)], &[&str])] = &[
        (None, &[], &[]),
        (Some("missing"), &[("/h/r/app/.stylelintrc", "{}")], &[]),
        (Some("unreadable"), &[("/h/r/app/unreadable", "{}"), ("/h/r/app/.stylelintrc", "{}")], &[]),
        (
            None,
            &[("/h/r/stylelint.config.mjs", "export default {}"), ("/h/r/app/sub/.stylelintrc", "{}")],
            &["/h/r/app/sub/.stylelintrc", "/h/r/stylelint.config.mjs"],
        ),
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
        let mut fs = present.iter().fold(FakeFiles::new(), |fs, &(path, text)| fs.with_file(path, text));
        if config == Some("unreadable") {
            fs = fs.with_failing_call(ports_fakes::FilesOp::ReadBytes, 1, ports::FileError::Other("denied".into()));
        }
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
        assert_eq!(stylelint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{present:?}");
    }
}
