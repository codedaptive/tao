//! `line_of`: the tested line a version is in; the one place the match is described.

/// The first of `lines` that `version` is in, `None` when it is in none. A version is in a line when, split on `.`,
/// it begins with every part of the line, part by part, compared as text (line `0.17` takes `0.17`, `0.17.0` and
/// `0.17.4`, never `0.170.1`; clippy's three-part line `0.1.95` takes `0.1.95`, never `0.1.94` or `0.1.96`). A
/// version with fewer parts than a line is not in it.
pub(crate) fn line_of(lines: &'static [&'static str], version: &str) -> Option<&'static str> {
    let parts: Vec<&str> = version.split('.').collect();
    lines.iter().copied().find(|line| line.split('.').enumerate().all(|(at, part)| parts.get(at) == Some(&part)))
}
