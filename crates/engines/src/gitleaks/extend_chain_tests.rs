// codechi:test zut
use super::extend_chain;
use std::path::{Path, PathBuf};

#[test]
fn extend_chain_stops_on_repeated_missing_or_rejected_configs() {
    for (next, rejected, count) in [(Some("extend.path='a'"), false, 2), (None, false, 1), (Some("[allowlist]"), true, 2)] {
        let read = |path: &Path| match path.to_str()? {
            "/r/a" => Some("extend.path='b'".to_string()),
            "/r/b" => next.map(String::from),
            _ => None,
        };
        let got: Vec<_> = extend_chain(Path::new("/r"), Some("a"), &read)
            .map(|(path, why)| (path, why.is_some())).collect();
        let expected = [(PathBuf::from("/r/a"), false), (PathBuf::from("/r/b"), rejected)];
        assert_eq!(got, expected[..count], "{next:?}");
    }
}
