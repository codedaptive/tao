use super::{line_refs_hit, line_refs_in, line_refs_pattern, line_refs_resolve, read_line_refs, rule_params, LineRefsFiles};
use crate::entry::{param_why, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule, ONLY_WITH_BASE_WHY};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

pub(crate) fn run_line_refs_with(
    read: &dyn Fn(&Path, &dyn Fn(&RelPath) -> bool, &[String]) -> Result<LineRefsFiles, Stop>,
    change: &dyn Fn(&Path, &str, &dyn Fn(&RelPath) -> bool) -> Result<Vec<(RelPath, Vec<Range<u32>>)>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let extensions = read_line_refs(&rule_params(entry, rule)?)
        .map_err(|err| failed(param_why(entry.name, err)))?;
    let base = if rule.only_with_base {
        Some(host.base.ok_or_else(|| Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() })?)
    } else {
        None
    };
    let keep = |path: &RelPath| rule.applies(path);
    let files = read(folder, &keep, &extensions)?;
    let added = base.map(|base| change(folder, base, &keep)).transpose()?;
    let pattern = line_refs_pattern(&extensions);
    let counts: BTreeMap<_, _> = files.counts.into_iter().collect();
    let listed: Vec<_> = counts.keys().cloned().collect();
    let mut hits = Vec::new();
    for (citing, text) in files.cited {
        let ranges = added.as_ref().map(|changes| {
            changes.iter().filter(|(path, _)| path == &citing).flat_map(|(_, lines)| lines).collect::<Vec<_>>()
        });
        for (index, text) in text.split_terminator('\n').enumerate() {
            let line = u32::try_from(index + 1)
                .map_err(|_| failed(format!("{} has more lines than cctao counts", folder.join(citing.as_str()).display())))?;
            if ranges.as_ref().is_some_and(|lines| !lines.iter().any(|range| range.contains(&line))) {
                continue;
            }
            for reference in line_refs_in(text, &pattern) {
                let candidates: Vec<_> = line_refs_resolve(&reference.path, &citing, &listed)
                    .into_iter().map(|path| (path.clone(), counts[&path])).collect();
                hits.extend(line_refs_hit(&citing, line, &reference, &candidates));
            }
        }
    }
    Ok(hits)
}
