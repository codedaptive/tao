// codechi:test zut
//! Unit tests for read_version.rs's clang-tidy arm.

use crate::read_version::read_version;

#[test]
fn read_version_reads_clang_tidy_layouts() {
    let rows = [
        ("clang-tidy", "LLVM (http://llvm.org/):\n  LLVM version 18.1.8\n  Optimized build.\n", Some("18.1.8")),
        ("clang-tidy", "Homebrew LLVM version 23.1.6\n  Optimized build.\n", Some("23.1.6")),
        ("clang-tidy", "LLVM (http://llvm.org/):\n  Optimized build.\n", None),
    ];
    for (program, printed, want) in rows {
        assert_eq!(read_version(program, printed).as_deref(), want, "{program:?} {printed:?} {want:?}");
    }
}
