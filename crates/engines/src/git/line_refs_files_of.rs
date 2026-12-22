use super::LineRefsFiles;
use crate::ripgrep::RipgrepLines;
use rules::RelPath;
use std::collections::BTreeMap;

pub(crate) fn line_refs_files_of(found: RipgrepLines, counted: RipgrepLines, targets: Vec<RelPath>) -> LineRefsFiles {
    let mut cited = found.matched;
    cited.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    let mut lengths = BTreeMap::new();
    for (path, line, _) in counted.matched {
        let count = lengths.entry(path).or_insert(Some(0));
        *count = (*count).max(Some(line));
    }
    for path in counted.binary {
        lengths.insert(path, None);
    }
    let counts = targets.into_iter().map(|path| {
        let count = lengths.get(&path).copied().unwrap_or(Some(0));
        (path, count)
    }).collect();
    LineRefsFiles { cited, counts }
}
