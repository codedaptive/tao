// codechi:test zut

use super::config_stop;
use crate::types::Stop;
use ports::FileError;
use std::path::{Path, PathBuf};

const FOLDER: &str = "/w/repo";

#[test]
fn config_stop_cases() {
    let json_off = (".markdownlint.json", "{\"MD013\": false}");
    let cjs = Path::new("docs").join(".markdownlint.cjs").display().to_string();
    let yml = Path::new("docs").join(".markdownlint.yml").display().to_string();
    let rows: [(&str, &str, &[&str], &[(&str, &str)], &str, &[&str]); 17] = [
        ("no config", "MD013", &["a.md"], &[], "none", &[]),
        ("options before the list", "MD999", &["a.md"], &[(".markdownlint-cli2.jsonc", "{}")], "failed", &[".markdownlint-cli2.jsonc"]),
        ("unlisted check", "MD999", &["a.md"], &[json_off], "not-listed", &["MD999", "markdownlint 0.42.2"]),
        ("a tag is not a check", "headings", &["a.md"], &[], "not-listed", &["headings"]),
        ("jsonc", "MD013", &["a.md"], &[(".markdownlint.jsonc", "{}")], "failed", &[".markdownlint.jsonc"]),
        ("cjs below", "MD013", &["docs/a.md"], &[("docs/.markdownlint.cjs", "")], "failed", &[cjs.as_str()]),
        ("unreadable", "MD013", &["a.md"], &[(".markdownlint.json", "UNREADABLE")], "failed", &[".markdownlint.json", "denied"]),
        ("invalid JSON", "MD013", &["a.md"], &[(".markdownlint.json", "{\"MD013\": ")], "failed", &[".markdownlint.json", "EOF"]),
        ("repeated key", "MD013", &["a.md"], &[(".markdownlint.json", "{\"a\": 1, \"a\": 2}")], "failed", &[".markdownlint.json", "duplicate key"]),
        ("quoted falsy yaml", "MD013", &["a.md"], &[(".markdownlint.yaml", "MD013: \"false\"\n")], "failed", &[".markdownlint.yaml", "line 1"]),
        ("extends", "MD013", &["a.md"], &[(".markdownlint.json", "{\"extends\": \"base.json\"}")], "failed", &["`extends`"]),
        ("off in json", "MD013", &["a.md"], &[json_off], "not-available", &[".markdownlint.json", "`MD013`"]),
        ("off by alias in yaml", "MD013", &["a.md"], &[(".markdownlint.yaml", "line-length: false\n")], "not-available",
            &[".markdownlint.yaml", "`line-length`"]),
        ("check in another case", "Line-Length", &["a.md"], &[json_off], "not-available", &["`MD013`"]),
        ("on with options", "MD013", &["a.md"], &[(".markdownlint.json", "{\"MD013\": {\"line_length\": 200}}")], "none", &[]),
        ("off in any applying config", "MD013", &["a.md", "docs/b.md"],
            &[(".markdownlint.json", "{}"), ("docs/.markdownlint.yml", "default: false\n")], "not-available",
            &[yml.as_str(), "`default`"]),
        ("a config no file reaches", "MD013", &["a.md"], &[("docs/.markdownlint.json", "{\"MD013\": false}")], "none", &[]),
    ];
    for (label, check, files, present, kind, tokens) in rows {
        let present: Vec<(PathBuf, &str)> = present.iter().map(|(path, text)| (Path::new(FOLDER).join(path), *text)).collect();
        let is_file = |path: &Path| present.iter().any(|(known, _)| known == path);
        let read = |path: &Path| match present.iter().find(|(known, _)| known == path) {
            Some((_, "UNREADABLE")) => Err(FileError::Other("permission denied".into())),
            Some((_, text)) => Ok(text.to_string()),
            None => Err(FileError::NotFound),
        };
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        let got = config_stop(check, Path::new(FOLDER), &files, &is_file, &read);
        let text = match (&got, kind) {
            (None, "none") => continue,
            (Some(Stop::Failed { code: None, stderr }), "failed") => stderr,
            (Some(Stop::NotListed { said }), "not-listed") => said,
            (Some(Stop::NotAvailable { why }), "not-available") => why,
            _ => panic!("{label}: expected {kind}, got {got:?}"),
        };
        for token in tokens {
            assert!(text.contains(token), "{label}: {token:?} not in {text:?}");
        }
    }
}

#[test]
fn config_stop_nested_path() {
    let stop = config_stop("MD013", Path::new(FOLDER), &["a/b/c.md".into()],
        &|path| path == Path::new("/w/repo/a/b/.markdownlint.cjs"), &|_| Ok(String::new()));
    let expected = if cfg!(windows) {
        r"markdownlint config a\b\.markdownlint.cjs: cctao reads only "
    } else {
        "markdownlint config a/b/.markdownlint.cjs: cctao reads only "
    };
    assert!(matches!(&stop, Some(Stop::Failed { code: None, stderr }) if stderr.starts_with(expected)), "{stop:?}");
}
