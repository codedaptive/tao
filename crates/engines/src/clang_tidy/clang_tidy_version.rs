//! `clang_tidy_version`: the version in clang-tidy's `--version` output.

use procio::Output;

/// For a probe that exited 0: on the first line of stdout that holds the word `version`, the word after it, with any
/// trailing `,` or `)` trimmed, when it starts with an ASCII digit. An LLVM release build puts that line second
/// (`LLVM (http://llvm.org/):`, then `  LLVM version 18.1.8`), which `version_word`'s first-line read misses;
/// Homebrew's and Ubuntu's put it first (`Homebrew LLVM version 23.1.6`). `None` for any other exit, when no line
/// holds `version`, or when on that first such line the word after it is missing or does not start with a digit: no
/// later line is read.
pub(crate) fn clang_tidy_version(out: &Output) -> Option<String> {
    if out.code != Some(0) {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().find(|line| line.split_whitespace().any(|word| word == "version"))?;
    let word = line.split_whitespace().skip_while(|word| *word != "version").nth(1)?;
    word.starts_with(|c: char| c.is_ascii_digit()).then(|| word.trim_end_matches([',', ')']).to_string())
}
