// codechi:test zut
use super::ruff_reads;
use crate::reads_at::ReadsAt;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn ruff_reads_only_the_pinned_settings_chain() {
    let rows: [(Option<&str>, &[(&str, &str)], &[&str]); 7] = [
        (None, &[("/r/ruff.toml", "not = [valid")], &["/r/ruff.toml"]),
        (None, &[], &[]),
        (None, &[("/ruff.toml", ""), ("/r/p/sub/.ruff.toml", "")], &[]),
        (None, &[("/r/pyproject.toml", "[tool.ruff]")], &["/r/pyproject.toml"]),
        (None, &[("/r/p/.ruff.toml", "extend='base.toml'"), ("/r/p/base.toml", "")], &["/r/p/.ruff.toml", "/r/p/base.toml"]),
        (Some("own.toml"), &[("/r/p/own.toml", ""), ("/r/ruff.toml", "")], &["/r/p/own.toml"]),
        (None, &[("/r/ruff.toml", "extend='missing.toml'")], &["/r/ruff.toml"]),
    ];
    let mut failed = Vec::new();
    for (config, files, want) in rows {
        let row = std::panic::catch_unwind(|| {
            let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Ruff, "F401") };
            let at = ReadsAt {
                folder: Path::new("/r/p"), top: Path::new("/r"), files: &[RelPath::new("sub/a.py")],
                fs: &files.iter().fold(FakeFiles::new(), |fs, &(path, text)| fs.with_file(path, text)),
                env: &|_| None,
            };
            assert_eq!(ruff_reads(&rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{files:?}");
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
        .with_failing_call(FilesOp::ReadBytes, 1, FileError::Other("permission denied".into()))
        .with_failing_call(FilesOp::ReadText, 1, FileError::Other("permission denied".into()));
    let rule = Rule::new("r", Engine::Ruff, "E711");
    let at = ReadsAt {
        folder: Path::new("/r/sub"), top: Path::new("/r"), files: &[RelPath::new("a.py")],
        fs: &files, env: &|_| None,
    };
    assert_eq!(ruff_reads(&rule, &at), vec![PathBuf::from("/r/sub/.ruff.toml")]);
}
