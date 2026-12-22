// codechi:test zut
use super::ruff_reads;
use crate::reads_at::ReadsAt;
use rules::{Engine, RelPath, Rule};
use std::path::{Path, PathBuf};

#[test]
fn ruff_reads_only_the_pinned_settings_chain() {
    let rows: [(Option<&str>, &[(&str, &str)], &[&str]); 6] = [
        (None, &[], &[]),
        (None, &[("/ruff.toml", ""), ("/r/p/sub/.ruff.toml", "")], &[]),
        (None, &[("/r/pyproject.toml", "[tool.ruff]")], &["/r/pyproject.toml"]),
        (None, &[("/r/p/.ruff.toml", "extend='base.toml'"), ("/r/p/base.toml", "")], &["/r/p/.ruff.toml", "/r/p/base.toml"]),
        (Some("own.toml"), &[("/r/p/own.toml", ""), ("/r/ruff.toml", "")], &["/r/p/own.toml"]),
        (None, &[("/r/ruff.toml", "extend='missing.toml'")], &["/r/ruff.toml"]),
    ];
    for (config, files, want) in rows {
        let rule = Rule { config: config.map(String::from), ..Rule::new("r", Engine::Ruff, "F401") };
        let at = ReadsAt {
            folder: Path::new("/r/p"), top: Path::new("/r"), files: &[RelPath::new("sub/a.py")],
            read: &|path| files.iter().find(|(name, _)| path == Path::new(name)).map(|(_, text)| text.to_string()),
            fs: &ports_fakes::FakeFiles::new(),
            env: &|_| None,
        };
        assert_eq!(ruff_reads(&rule, &at), want.iter().map(PathBuf::from).collect::<Vec<_>>(), "{files:?}");
    }
}
