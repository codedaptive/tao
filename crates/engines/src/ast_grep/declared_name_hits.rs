use super::{declared_name_of, NamedMatch, ResolveEntry};
use crate::Hit;
use rules::RelPath;
use std::collections::HashMap;

pub(crate) fn declared_name_hits(entry: &ResolveEntry, files: &[RelPath], functions: &[NamedMatch]) -> Vec<Hit> {
    let mut declared = Vec::new();
    let mut by_name = HashMap::new();
    for path in files {
        if let Some(name) = declared_name_of(entry, path.as_str()) {
            by_name.entry(name.clone()).or_insert_with(Vec::new).push(path.as_str());
            declared.push((path, name));
        }
    }
    let mut by_file = HashMap::new();
    for function in functions {
        by_file.entry(&function.path).or_insert_with(Vec::new).push(function);
    }
    let mut hits = Vec::new();
    for (path, name) in declared {
        let prefix = format!("resolve entry {} ({}) declares {name}", entry.number, entry.call);
        let mut found = by_file.remove(path).unwrap_or_default();
        found.sort_by_key(|f| f.line);
        let names: Vec<_> = found.iter().map(|f| f.name.as_str()).collect();
        if names != [name.as_str()] {
            let defined = if names.is_empty() { "no module-level function".into() } else { names.join(", ") };
            hits.push(Hit {
                path: path.clone(),
                line: found.first().map(|f| f.line),
                col: None,
                what: format!("{prefix} here, but the file defines {defined}"),
            });
        }
        let paths = &by_name[&name];
        if paths.len() >= 2 {
            let others = paths.iter().copied().filter(|p| *p != path.as_str()).collect::<Vec<_>>().join(", ");
            hits.push(Hit {
                path: path.clone(),
                line: None,
                col: None,
                what: format!("{prefix} in {} files ({others}); Ting binds none of them", paths.len()),
            });
        }
    }
    hits
}
