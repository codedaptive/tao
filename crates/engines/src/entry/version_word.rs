//! `version_word`: the version in an engine's usual `--version` output.

use procio::Output;

pub fn version_word(out: &Output) -> Option<String> {
    if out.code != Some(0) {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().find(|line| !line.trim().is_empty())?;
    let word = line.split_whitespace().find_map(|word| {
        let bare = word.strip_prefix('v').unwrap_or(word);
        bare.starts_with(|c: char| c.is_ascii_digit()).then_some(bare)
    })?;
    Some(word.trim_end_matches([',', ')']).to_string())
}
