// codechi:test zut

use super::clang_tidy_version;
use procio::Output;

#[test]
fn clang_tidy_version_reads_the_word_after_version() {
    let rows: [(i32, &[u8], Option<&str>); 8] = [
        (0, b"version\nclang version 1.2.3", None),
        (0, b"version x1\nversion 1.2.3", None),
        (0, b"LLVM version 23.1.6),", Some("23.1.6")),
        (0, b"Homebrew LLVM version 23.1.6\n  Optimized build.\n", Some("23.1.6")),
        (0, b"LLVM (http://llvm.org/):\n  LLVM version 18.1.8\n  Optimized build.\n", Some("18.1.8")),
        (0, b"Ubuntu LLVM version 18.1.3\n  Optimized build.\n", Some("18.1.3")),
        (1, b"Homebrew LLVM version 23.1.6\n", None),
        (0, b"LLVM (http://llvm.org/):\n  Optimized build.\n", None),
    ];
    for (code, stdout, want) in rows {
        let out = Output { code: Some(code), stdout: stdout.to_vec(), stderr: Vec::new() };
        assert_eq!(clang_tidy_version(&out).as_deref(), want, "{code} {:?}", String::from_utf8_lossy(stdout));
    }
}
