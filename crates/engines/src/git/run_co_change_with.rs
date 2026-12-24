//! `run_co_change_with`: a git `co_change` rule's flow, with the change read by a given reader.

use super::{co_change_hit, read_co_change};
use crate::entry::{param_why, Entry};
use crate::host::Host;
use crate::rule_params::rule_params;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule, ONLY_WITH_BASE_WHY};
use std::path::Path;

/// The one hit, or none, of the `co_change` rule `rule` under `folder` (canonical), `read` giving the files the change
/// touches (relative to `folder`, sorted, each with its first added line) for a folder and a base. The run loop
/// settles refusals (`refused`) before this flow. Each step can stop the rule, in this order:
/// 1. the params, `rule_params`, are read with `read_co_change`: a param it cannot read, or a value with no JSON form,
///    is `Failed` with no exit code and `param_why`'s text;
/// 2. no `host.base` is `NotAvailable` with `rules::ONLY_WITH_BASE_WHY`: the rule judges only what a change touches,
///    and nothing is read;
/// 3. `read(folder, base, keep)`, or its `Stop`, with `keep` saying yes only to a file the rule's scope keeps
///    (`rule.applies`) and `changed` matches, so the reader reads a line only for a file that can be the finding's;
///    its files are judged by `co_change_hit`.
///
/// Nothing runs through the host and `check_run` is never called, so `host.raw_chars` stays `None`.
pub(crate) fn run_co_change_with(
    read: &dyn Fn(&Path, &str, &dyn Fn(&RelPath) -> bool) -> Result<Vec<(RelPath, Option<u32>)>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let co = read_co_change(&rule_params(rule))
        .map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let Some(base) = host.base else {
        return Err(Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() });
    };
    let files = read(folder, base, &|path| rule.applies(path) && co.changed.matches(path))?;
    Ok(co_change_hit(rule, &co, &files).into_iter().collect())
}
