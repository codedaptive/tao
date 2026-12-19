// codechi:test zut
use super::RIPGREP;
use procio::Output;

#[test]
fn reads_the_version_from_the_first_line() {
    let out = Output { code: Some(0), stdout: b"ripgrep 15.2.0\n\nfeatures:+pcre2\n".to_vec(), stderr: vec![] };
    assert_eq!((RIPGREP.version.unwrap().read)(&out).as_deref(), Some("15.2.0"));
}
