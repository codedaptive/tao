// codechi:test zut
//! ZUT for swift_version.rs: the word after `Swift version`, from macOS's and Linux's `swift --version`, for exit 0
//! only.

use super::swift_version;
use procio::Output;

#[test]
fn swift_version_cases() {
    let mac = "Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9 clang-2100.4.1.1)\nTarget: arm64-apple-macosx27.3.0\n";
    let rows: [(&str, i32, &str, &str, Option<&str>); 7] = [
        ("stderr only", 0, "", mac, Some("6.4.2")),
        ("bare marker", 0, "Swift version", "Swift version ", None),
        ("macOS: the driver on stderr", 0, mac, "swift-driver version: 1.168.6 ", Some("6.4.2")),
        (
            "driver and Swift on one line",
            0,
            "swift-driver version: 1.168.6 Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9 clang-2100.4.1.1)\n",
            "",
            Some("6.4.2"),
        ),
        ("Linux", 0, "Swift version 6.0.3 (swift-6.0.3-RELEASE)\nTarget: x86_64-unknown-linux-gnu\n", "", Some("6.0.3")),
        ("no Swift version", 0, "swift-driver version: 1.168.6\n", "", None),
        ("exit 1", 1, mac, "", None),
    ];
    for (label, code, stdout, stderr, expected) in rows {
        let out = Output { code: Some(code), stdout: stdout.into(), stderr: stderr.into() };
        assert_eq!(swift_version(&out).as_deref(), expected, "{label}");
    }
}
