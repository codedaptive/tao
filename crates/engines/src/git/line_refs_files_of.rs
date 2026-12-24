use super::LineRefsFiles;
use crate::ripgrep::RipgrepLines;
use rules::RelPath;
use std::collections::BTreeMap;

pub(crate) fn line_refs_files_of(found: Vec<RipgrepLines>, counted: Vec<RipgrepLines>, targets: Vec<RelPath>) -> LineRefsFiles {
    let mut cited: Vec<_> = found.into_iter().flat_map(|batch| batch.matched).collect();
    cited.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    let mut lengths = BTreeMap::new();
    for batch in counted {
        for matched in batch.matched {
            if let Some(count) = lengths.entry(matched.path).or_insert(Some(0)) {
                *count = matched.line.max(*count);
            }
        }
        for path in batch.binary {
            lengths.insert(path, None);
        }
    }
    let counts = targets.into_iter().map(|path| {
        let count = lengths.get(&path).copied().unwrap_or(Some(0));
        (path, count)
    }).collect();
    LineRefsFiles { cited, counts }
}
