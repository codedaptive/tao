// codechi:test zut
use super::extend_chain;
use std::path::{Path, PathBuf};

#[test]
fn extend_chain_stops_on_repeated_missing_or_rejected_configs() {
    for (label, next, rejected, count) in [
        ("a extends b and b extends a", Some("extend.path='a'"), false, 2),
        ("missing config", None, false, 1),
        ("rejected config", Some("[allowlist]"), true, 2),
    ] {
        let read = |path: &Path| {
            if path == Path::new("/r/a") {
                Some("extend.path='b'".to_string())
            } else if path == Path::new("/r/b") {
                next.map(String::from)
            } else {
                None
            }
        };
        let got: Vec<_> = extend_chain(Path::new("/r"), Some("a"), &read)
            .map(|(path, why)| (path, why.is_some())).collect();
        let expected = [(PathBuf::from("/r/a"), false), (PathBuf::from("/r/b"), rejected)];
        assert_eq!(got, expected[..count], "{label}");
    }
}

#[test]
fn extend_chain_ends_an_aliased_cycle() {
    let read = |path: &Path| {
        if path == Path::new("/r/a") || path == Path::new("/r/../r/a") {
            Some("extend.path='../r/a'".to_string())
        } else {
            None
        }
    };
    assert_eq!(
        extend_chain(Path::new("/r"), Some("a"), &read)
            .map(|(path, why)| (path, why.is_some()))
            .take(10)
            .collect::<Vec<_>>(),
        vec![(PathBuf::from("/r/a"), false), (PathBuf::from("/r/../r/a"), false)]
    );
}
