// codechi:test zut
use super::eslint_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn eslint_reads_lists_applicable_configs() {
    let rows: &[(Option<&str>, &[&str], &[&str])] = &[
        (None, &[], &[]),
        (Some("missing.js"), &["/h/r/app/eslint.config.js"], &[]),
        (None, &["/h/eslint.config.mjs", "/h/eslint.config.js"], &["/h/eslint.config.js"]),
        (None, &["/h/eslint.config.cjs", "/h/eslint.config.mjs"], &["/h/eslint.config.mjs"]),
        (None, &["/h/eslint.config.ts", "/h/eslint.config.cjs"], &["/h/eslint.config.cjs"]),
        (None, &["/h/eslint.config.mts", "/h/eslint.config.ts"], &["/h/eslint.config.ts"]),
        (None, &["/h/eslint.config.cts", "/h/eslint.config.mts"], &["/h/eslint.config.mts"]),
        (None, &["/h/eslint.config.cts"], &["/h/eslint.config.cts"]),
        (None, &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.cts", "/h/r/app/sub/eslint.config.js"],
            &["/h/eslint.config.mjs", "/h/r/app/sub/eslint.config.js"]),
        (None, &["/h/r/eslint.config.ts", "/h/r/app/eslint.config.mts"], &["/h/r/app/eslint.config.mts"]),
        (Some("own.js"), &["/h/r/app/own.js", "/h/r/app/eslint.config.js"], &["/h/r/app/own.js"]),
        (None, &["/h/r/app/eslint-suppressions.json"], &["/h/r/app/eslint-suppressions.json"]),
    ];
    let unreadable = (Some("own.js"), &["/h/r/app/own.js", "/h/r/app/eslint.config.js"][..], &[][..]);
    let cases = rows.iter().map(|&row| ("config", FakeFiles::new(), row));
    for (name, files, (config, present, expected)) in cases.chain([
        ("unreadable explicit config", FakeFiles::new().with_failing_call(FilesOp::ReadBytes, 1, FileError::Outside), unreadable),
    ]) {
        let mut rule = Rule::new("r", Engine::Eslint, "no-debugger");
        rule.config = config.map(String::from);
        let at = ReadsAt {
            folder: Path::new("/h/r/app"), top: Path::new("/h/r"),
            files: &[RelPath::new("a.js"), RelPath::new("sub/b.js")],
            fs: &present.iter().fold(files, |fs, path| fs.with_file(path, "")),
            env: &|key| match key {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/x".into()),
                _ => None,
            },
        };
        assert_eq!(eslint_reads(&rule, &at), expected.iter().map(PathBuf::from).collect::<Vec<_>>(), "{name}: {present:?}");
    }
}
