//! `read_version`: an independent reader of the version word an engine's version probe printed, written out here by
//! hand so the acceptance cases check cctao's reading against a second one. Each arm follows the engines reader it
//! names, with these differences: it reads one text, `printed` (`probed_version_with` passes stdout;
//! `write_head_into`'s `version`, stdout else stderr), where engines' readers read stdout alone and `swift_version`
//! tries stdout, then stderr, each on its own; it does not look at the exit code (its callers do), where engines'
//! readers return None for a failed probe (all but `markdownlint_version`, which ignores it); and it keeps a word only
//! when it starts with an ASCII digit, which engines' `pmd_version`, `shellcheck_version` and `swift_version` do not
//! require (shellcheck's requires only that it be non-empty).

use std::path::Path;

/// The version in `printed`, the text `program`'s version probe printed, the reader chosen by the program's file name,
/// so `/usr/bin/swift` reads as `swift`:
/// - `eslint` (`eslint_version`): the first non-empty line, trimmed, one leading `v` stripped (`v10.15.0`);
/// - `markdownlint-cli2` (`markdownlint_version`, probe `--help`): on the first non-empty line, the word after a
///   leading `markdownlint-cli2 v`;
/// - `pmd` (`pmd_version`): the second word of the first line starting `PMD ` (its ASCII-art banner comes first);
/// - `shellcheck` (`shellcheck_version`): the text after `version:` on the first line that starts with it (leading
///   space ignored), trimmed (`version: 0.11.0`), since its first line is its name;
/// - `swift` (`swift_version`, swift-package's version): the word after the first `Swift version ` (marker with a
///   trailing space) anywhere in `printed`, Swift's own version
///   (`swift-driver version: 1.168.6 Apple Swift version 6.4.2 (...)` gives `6.4.2`; on Linux the line opens with
///   `Swift version`), not the driver's version that opens the macOS line;
/// - `clang-tidy` (`clang_tidy_version`): on the first line with a word exactly `version`, the word after it, with a
///   trailing `,` or `)` trimmed, since LLVM's release build puts `LLVM (http://llvm.org/):` first and the version on
///   the next line (`  LLVM version 18.1.8`), while Homebrew and Ubuntu builds print it on one line
///   (`Homebrew LLVM version 23.1.6`, `Ubuntu LLVM version 18.1.3`);
/// - any other program (`version_word`): on the first non-empty line, the first word starting with an ASCII digit
///   once one leading `v` is stripped (`v1.7.12` gives `1.7.12`), with a trailing `,` or `)` trimmed.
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
        "clang-tidy" => printed
            .lines()
            .find(|line| line.split_whitespace().any(|word| word == "version"))
            .and_then(|line| line.split_whitespace().skip_while(|word| *word != "version").nth(1))
            .map(|word| word.trim_end_matches([',', ')'])),
        _ => first
            .split_whitespace()
            .find_map(|w| {
                let bare = w.strip_prefix('v').unwrap_or(w);
                bare.starts_with(|c: char| c.is_ascii_digit()).then_some(bare)
            })
            .map(|w| w.trim_end_matches([',', ')'])),
    };
    version.filter(|v| v.starts_with(|c: char| c.is_ascii_digit())).map(str::to_string)
}
