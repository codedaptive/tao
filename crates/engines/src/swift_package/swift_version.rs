//! `swift_version`: the Swift version `swift --version` names.

use procio::Output;

/// For a run that exited 0, the whitespace-delimited word right after `Swift version` in stdout, else in stderr; None
/// when neither holds it. The marker, not the first version word: on macOS `swift --version` prints the driver's
/// `swift-driver version: 1.168.6 ` on stderr and `Apple Swift version 6.4.2 (swiftlang-6.4.2.1.9 clang-2100.4.1.1)`
/// on stdout (seen 2026-12-01, Swift 6.4.2), so the first version word can be the driver's. On Linux the line opens
/// with `Swift version`.
pub fn swift_version(out: &Output) -> Option<String> {
    if out.code != Some(0) {
        return None;
    }
    [&out.stdout, &out.stderr].into_iter().find_map(|printed| {
        let text = String::from_utf8_lossy(printed);
        let (_, after) = text.split_once("Swift version")?;
        after.split_whitespace().next().map(str::to_string)
    })
}
