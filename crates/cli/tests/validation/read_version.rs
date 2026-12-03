//! `read_version`: the version word an engine's version probe printed, read as engines' reader for that program
//! reads it, written out here by hand so the acceptance cases check cctao's reading against their own; except
//! clang-tidy, whose arm reads the word after `LLVM version` anywhere, where engines' `version_word` reads the first
//! line only.

use std::path::Path;

/// The version in `printed`, the text `program`'s version probe printed, the reader chosen by the program's file name,
/// so `/usr/bin/swift` reads as `swift`:
/// - `eslint` (`eslint_version`): the first non-empty line, trimmed, one leading `v` stripped (`v10.15.0`);
/// - `markdownlint-cli2` (`markdownlint_version`, probe `--help`): on the first non-empty line, the word after a
///   leading `markdownlint-cli2 v`;
/// - `pmd` (`pmd_version`): the second word of the first line starting `PMD ` (its ASCII-art banner comes first);
/// - `shellcheck` (`shellcheck_version`): the text after `version:` on the first line that starts with it (leading
///   space ignored), trimmed (`version: 0.11.0`), since its first line is its name;
/// - `swift` (swift-package's version): the word after the first `Swift version ` anywhere, Swift's own version
///   (`swift-driver version: 1.168.6 Apple Swift version 6.4.2 (...)` gives `6.4.2`; on Linux the line opens with
///   `Swift version`), not the driver's version that opens the macOS line;
/// - `clang-tidy`: the word after the first `LLVM version ` anywhere, since LLVM's release build puts
///   `LLVM (http://llvm.org/):` first and the version on the next line (`  LLVM version 23.1.6`), while distro and
///   Homebrew builds print it on one line (`Ubuntu LLVM version 18.1.3`, `Homebrew LLVM version 21.1.0`);
/// - any other program (`version_word`): on the first non-empty line, the first word starting with an ASCII digit,
///   with a trailing `,` or `)` trimmed.
///
/// None when that reading finds nothing or what it finds does not start with an ASCII digit.
pub fn read_version(program: &str, printed: &str) -> Option<String> {
    let first = printed.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
    let version = match Path::new(program).file_name().and_then(|name| name.to_str()).unwrap_or(program) {
        "eslint" => first.trim().strip_prefix('v').or(Some(first.trim())),
        "markdownlint-cli2" => {
            first.trim_start().strip_prefix("markdownlint-cli2 v").and_then(|rest| rest.split_whitespace().next())
        }
        "pmd" => printed.lines().find(|line| line.starts_with("PMD ")).and_then(|line| line.split_whitespace().nth(1)),
        "shellcheck" => printed.lines().find_map(|line| line.trim_start().strip_prefix("version:")).map(str::trim),
        "swift" => printed.split_once("Swift version ").and_then(|(_, rest)| rest.split_whitespace().next()),
        "clang-tidy" => printed.split_once("LLVM version ").and_then(|(_, rest)| rest.split_whitespace().next()),
        _ => first
            .split_whitespace()
            .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
            .map(|w| w.trim_end_matches([',', ')'])),
    };
    version.filter(|v| v.starts_with(|c: char| c.is_ascii_digit())).map(str::to_string)
}
