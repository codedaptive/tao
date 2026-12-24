use super::{line_refs_hit, line_refs_in, line_refs_pattern, line_refs_resolve, read_line_refs, LineRefsFiles};
use crate::availability_with::availability_with;
use crate::entry::{param_why, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::ripgrep::RipgrepMatch;
use crate::rule_params::rule_params;
use crate::types::{Availability, Hit, Stop};
use rules::{Engine, RelPath, Rule, ONLY_WITH_BASE_WHY};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

pub(crate) fn run_line_refs_with(
    list: &dyn Fn(&Path) -> Result<Vec<RelPath>, Stop>,
    read: &dyn Fn(&Path, Vec<RelPath>, &dyn Fn(&RelPath) -> bool, &[String], &str, &Host) -> Result<LineRefsFiles, Stop>,
    change: &dyn Fn(&Path, &str, &dyn Fn(&RelPath) -> bool) -> Result<Vec<(RelPath, Vec<Range<u32>>)>, Stop>,
    probe: fn(&Entry, &Path, &Host) -> Option<String>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let extensions = read_line_refs(&rule_params(rule))
        .map_err(|err| failed(param_why(entry.name, err)))?;
    let base = if rule.only_with_base {
        Some(host.base.ok_or_else(|| Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() })?)
    } else {
        None
    };
    let paths = list(folder)?;
    if let Availability::NotAvailable { why } = availability_with(Engine::Ripgrep, None, folder, host, probe) {
        return Err(Stop::NotAvailable { why });
    }
    let pattern = line_refs_pattern(&extensions);
    let keep = |path: &RelPath| rule.applies(path);
    let files = read(folder, paths, &keep, &extensions, pattern.as_str(), host)?;
    let added = base.map(|base| change(folder, base, &keep)).transpose()?;
    let counts: BTreeMap<_, _> = files.counts.into_iter().collect();
    let listed: Vec<_> = counts.keys().cloned().collect();
    let mut hits = Vec::new();
    for RipgrepMatch { path: citing, line, submatches, .. } in files.cited {
        if added.as_ref().is_some_and(|changes| !changes.iter().any(|(path, ranges)| {
            path == &citing && ranges.iter().any(|range| range.contains(&line))
        })) {
            continue;
        }
        for reference in submatches.iter().flat_map(|text| line_refs_in(text, &pattern)) {
            let candidates: Option<Vec<_>> = line_refs_resolve(&reference.path, &citing, &listed)
                .into_iter().map(|path| counts[&path].map(|count| (path, count))).collect();
            if let Some(candidates) = candidates {
                hits.extend(line_refs_hit(&citing, line, &reference, &candidates));
            }
        }
    }
    Ok(hits)
}
