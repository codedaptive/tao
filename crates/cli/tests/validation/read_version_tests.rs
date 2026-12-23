// codechi:test zut

use crate::read_version::read_version;

#[test]
fn read_version_reads_printed_layouts() {
    let rows = [
        ("clang-tidy", "LLVM (http://llvm.org/):\n  LLVM version 18.1.8\n  Optimized build.\n", Some("18.1.8")),
        ("clang-tidy", "Homebrew LLVM version 23.1.6\n  Optimized build.\n", Some("23.1.6")),
        ("clang-tidy", "LLVM (http://llvm.org/):\n  Optimized build.\n", None),
        ("actionlint", "1.7.12\ninstalled by downloading from release page\n", Some("1.7.12")),
        ("actionlint", "v1.7.12 / installed by building from source\n", Some("1.7.12")),
    ];
    for (program, printed, want) in rows {
        assert_eq!(read_version(program, printed).as_deref(), want, "{program:?} {printed:?} {want:?}");
    }
}
