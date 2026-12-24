// codechi:test zut
use super::extend_chain;
use std::path::{Path, PathBuf};

#[test]
fn extend_chain_stops_on_repeated_missing_or_rejected_configs() {
    let siblings = "Extend.path='b'\nextend.path='c'";
    let rows: &[(&str, &str, Option<&str>, &[(&str, bool)])] = &[
        ("a extends b and b extends a", "extend.path='b'", Some("extend.path='a'"), &[("/r/a", false), ("/r/b", false)]),
        ("missing config", "extend.path='b'", None, &[("/r/a", false)]),
        ("rejected config", "extend.path='b'", Some("[allowlist]"), &[("/r/a", false), ("/r/b", true)]),
        (
            "siblings before descendants",
            siblings,
            Some("extend.path='d'"),
            &[("/r/a", false), ("/r/b", false), ("/r/c", false), ("/r/d", false)],
        ),
        ("a rejection drops pending siblings", siblings, Some("[allowlist]"), &[("/r/a", false), ("/r/b", true)]),
    ];
    for &(label, first, next, expected) in rows {
        let read = |path: &Path| {
            if path == Path::new("/r/a") {
                Ok(Some(first.to_string()))
            } else if path == Path::new("/r/b") {
                Ok(next.map(String::from))
            } else if path == Path::new("/r/c") || path == Path::new("/r/d") {
                Ok(Some(String::new()))
            } else {
                Ok(None)
            }
        };
        let got: Vec<_> = extend_chain(Path::new("/r"), Some("a"), &read)
            .map(|(path, why)| (path, why.is_some())).collect();
        let want: Vec<_> = expected.iter().map(|&(path, rejected)| (PathBuf::from(path), rejected)).collect();
        assert_eq!(got, want, "{label}");
    }
}

#[test]
fn extend_chain_stops_at_an_unreadable_member() {
    let read = |path: &Path| {
        if path == Path::new("/r/a") {
            Ok(Some("extend.path='b'".to_string()))
        } else if path == Path::new("/r/b") {
            Err("permission denied".to_string())
        } else {
            Ok(None)
        }
    };
    assert_eq!(
        extend_chain(Path::new("/r"), Some("a"), &read).collect::<Vec<_>>(),
        vec![
            (PathBuf::from("/r/a"), None),
            (PathBuf::from("/r/b"), Some("gitleaks config `b` cannot be read (permission denied), so cctao cannot tell whether it declares an allowlist and reads no findings under it".to_string())),
        ]
    );
}

#[test]
fn extend_chain_ends_an_aliased_cycle() {
    let read = |path: &Path| {
        if path == Path::new("/r/a") || path == Path::new("/r/../r/a") {
            Ok(Some("extend.path='../r/a'".to_string()))
        } else {
            Ok(None)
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
