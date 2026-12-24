//! `keep_added`: the findings on lines added since the base commit, the findings with no line in a file that gained
//! lines, the findings under an untracked prefix entry, and every finding of the `git` engine.

use super::{path_from_top, ranges_hold};
use rules::{Engine, Finding};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

pub(crate) fn keep_added(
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
            let path = path_from_top(folder, finding.path.as_str());
            under.iter().any(|prefix| path.starts_with(prefix))
                || added.get(&path).is_some_and(|ranges| match finding.line() {
                    Some(line) => ranges_hold(ranges, line),
                    None => !ranges.is_empty(),
                })
        })
        .collect()
}
