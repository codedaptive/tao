//! `keep_added`: the findings on lines added since the base commit, the findings with no line in a file that gained
//! lines, the findings under an untracked prefix entry, and every finding of the `git` engine.

use rules::{Engine, Finding};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Component, Path, PathBuf};

/// Keeps each finding whose engine is `git`, at any line, a finding with no line included, because its check judged
/// the change itself rather than the lines it sits on. Keeps each other finding whose path, re-rooted from the rule
/// file's `folder` to the repository top, is a key of `added` with a range holding its line, or, for a finding with no
/// line, a key of `added` with at least one range (a file that only lost lines has none, so brings none); also keeps
/// each finding under an entry of `under` (an untracked nested repository) at any line, a finding with no line
/// included. Drops every other finding and keeps the order. `added` maps each path, relative to the repository top,
/// to its added lines as 1-based half-open ranges; the caller gives an untracked file, and one added since the base,
/// at least one range. `under` entries are relative to the repository top and match whole components (`nested/`
/// covers `nested/deep/d.rs`, never `nestedx/c.rs`). `folder` is relative to the repository top; "" and "." both mean
/// the top.
pub fn keep_added(
    findings: Vec<Finding>,
    added: &BTreeMap<PathBuf, Vec<Range<u32>>>,
    under: &[PathBuf],
    folder: &Path,
) -> Vec<Finding> {
    findings
        .into_iter()
        .filter(|finding| {
            if finding.engine == Engine::Git {
                return true;
            }
            let path = from_top(folder, finding);
            under.iter().any(|prefix| path.starts_with(prefix))
                || added.get(&path).is_some_and(|ranges| match finding.line() {
                    Some(line) => ranges.iter().any(|range| range.contains(&line)),
                    None => !ranges.is_empty(),
                })
        })
        .collect()
}

/// `folder` joined with the finding's path, every "." component dropped, so the result compares equal to a key of
/// `added` (`Path::new(".").join("src/a.rs")` keeps its "./" and would not).
fn from_top(folder: &Path, finding: &Finding) -> PathBuf {
    folder
        .components()
        .chain(Path::new(finding.path.as_str()).components())
        .filter(|component| *component != Component::CurDir)
        .collect()
}
