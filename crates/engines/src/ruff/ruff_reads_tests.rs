// codechi:test zut
use super::ruff_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

const NOT_TEXT: &str = "not text";

type Row<'a> = (Option<&'a str>, &'a [(&'a str, &'a str)], Result<&'a [&'a str], &'a str>);

#[test]
fn ruff_reads_only_the_pinned_settings_chain() {
    let rows: &[Row] = &[
        (None, &[("/r/ruff.toml", "not = [valid")], Ok(&["/r/ruff.toml"])),
        (None, &[], Ok(&[])),
        (None, &[("/ruff.toml", ""), ("/r/p/sub/.ruff.toml", "")], Ok(&[])),
        (None, &[("/r/pyproject.toml", "[tool.ruff]")], Ok(&["/r/pyproject.toml"])),
        (None, &[("/r/p/.ruff.toml", "extend='base.toml'"), ("/r/p/base.toml", "")], Ok(&["/r/p/.ruff.toml", "/r/p/base.toml"])),
        (Some("own.toml"), &[("/r/p/own.toml", ""), ("/r/ruff.toml", "")], Ok(&["/r/p/own.toml"])),
        (None, &[("/r/ruff.toml", "extend='missing.toml'")], Ok(&["/r/ruff.toml"])),
        (
            None, &[("/r/p/pyproject.toml", NOT_TEXT), ("/r/ruff.toml", "")],
            Err("/r/p/pyproject.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
        (
            None, &[("/r/p/.ruff.toml", "extend='base.toml'"), ("/r/p/base.toml", NOT_TEXT)],
            Err("/r/p/base.toml: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"),
        ),
    ];
    let mut failed = Vec::new();
    for &(config, files, want) in rows {
        let row = std::panic::catch_unwind(|| {
            let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Ruff, "F401") };
            let at = ReadsAt {
                folder: Path::new("/r/p"), top: Path::new("/r"), files: &[RelPath::new("sub/a.py")],
                fs: &files.iter().fold(FakeFiles::new(), |fs, &(path, text)| {
                    fs.with_file(path, if text == NOT_TEXT { b"\xff\xfe".as_slice() } else { text.as_bytes() })
                }),
                env: &|_| None,
            };
            let want = want.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>()).map_err(String::from);
            assert_eq!(ruff_reads(&rule, &at).map_err(|why| why.replace('\\', "/")), want, "{files:?}");
        });
        if row.is_err() { failed.push(files); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn ruff_reads_stops_at_unreadable_nearer_settings() {
    let files = FakeFiles::new()
        .with_file("/r/sub/.ruff.toml", "")
        .with_file("/r/ruff.toml", "")
        .with_failing_call(FilesOp::ReadText, 2, FileError::Other("permission denied".into()));
    let rule = Rule::new("r", Engine::Ruff, "E711");
    let at = ReadsAt {
        folder: Path::new("/r/sub"), top: Path::new("/r"), files: &[RelPath::new("a.py")],
        fs: &files, env: &|_| None,
    };
    let why = "/r/sub/.ruff.toml: cctao cannot read it: permission denied; exceptions go in the rule file";
    assert_eq!(ruff_reads(&rule, &at).map_err(|why| why.replace('\\', "/")), Err(why.to_string()));
}
