//! `run_rules_listed`: every rule of a rule file run through a host, a rule cctao refuses, whose paths match no file
//! of its folder, or none of whose files lies under the paths given settled before anything runs.

use crate::checked_files::checked_files;
use crate::groups_of::groups_of;
use crate::host::Host;
use crate::narrows::narrows;
use crate::no_file_match::{no_file_match, NO_FILE_MATCH_WHY};
use crate::no_file_under::no_file_under;
use crate::paths_given::paths_given;
use crate::refused::refused;
use crate::rule_run_of::rule_run_of;
use crate::run_group::run_group;
use crate::runs_apart::runs_apart;
use crate::types::{EngineVersion, HitsFn, RuleRun, Stop};
use rules::{RelPath, Rule, RuleFile, RuleOutcome, NO_FILE_UNDER_PATHS_WHY};
use std::path::Path;

pub(crate) fn run_rules_listed(
    file: &RuleFile,
    folder: Result<&Path, &Stop>,
    only: &[RelPath],
    host: &Host,
    versions: &[EngineVersion],
    files: Option<&[RelPath]>,
    scripts: Option<&[RelPath]>,
    hits: &HitsFn,
) -> Vec<RuleRun> {
    let mut runs: Vec<(usize, RuleRun)> = Vec::new();
    let mut running: Vec<usize> = Vec::new();
    for (at, rule) in file.rules.iter().enumerate() {
        if let Some(stop) = refused(rule) {
            runs.push((at, rule_run_of(file, rule, Err(stop), only, versions, None).with_files(Vec::new())));
            continue;
        }
        let no_files = match files {
            Some(files) if no_file_match(rule, files) => Some(NO_FILE_MATCH_WHY),
            Some(files) if no_file_under(rule, files, scripts, only, folder.ok()) => Some(NO_FILE_UNDER_PATHS_WHY),
            _ => None,
        };
        match no_files {
            Some(why) => {
                let run = RuleRun::new(rule.id.clone(), rule.engine, RuleOutcome::Findings(Vec::new()), None);
                runs.push((at, run.with_no_files(why).with_files(Vec::new())));
            }
            None => running.push(at),
        }
    }
    let rules: Vec<Rule> = running.iter().map(|at| file.rules[*at].clone()).collect();
    let given = paths_given(only, files);
    let narrowed = Host { only: &given, ..*host };
    let apart = Host { only: &[], ..*host };
    let with_checked = |rule: &Rule, run: RuleRun| {
        let cut: &[RelPath] = if narrows(rule, folder, &given) { &given } else { &[] };
        match (folder, checked_files(rule, &run, files, scripts, cut)) {
            (Err(_), _) => run.with_files(Vec::new()),
            (Ok(_), Some(checked)) => run.with_files(checked),
            (Ok(_), None) => run,
        }
    };
    for group in groups_of(&rules, folder, host) {
        if let [at] = group[..] {
            let host = if runs_apart(&rules[at]) { &apart } else { &narrowed };
            let run = run_alone(file, &rules[at], folder, only, host, versions, hits);
            runs.push((running[at], with_checked(&rules[at], run)));
            continue;
        }
        let members: Vec<&Rule> = group.iter().map(|at| &rules[*at]).collect();
        let group_runs = run_group(file, &members, folder, only, &narrowed, versions, hits);
        let checked = members.iter().zip(group_runs).map(|(rule, run)| with_checked(rule, run)).collect();
        runs.extend(group.iter().map(|at| running[*at]).zip(carrier_union(checked)));
    }
    runs.sort_by_key(|(at, _)| *at);
    runs.into_iter().map(|(_, run)| run).collect()
}

fn run_alone(
    file: &RuleFile,
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    only: &[RelPath],
    host: &Host,
    versions: &[EngineVersion],
    hits: &HitsFn,
) -> RuleRun {
    use super::skipped_from::skipped_from;

    host.raw_chars.set(None);
    host.skipped.set(Vec::new());
    let got = hits(rule, folder, host);
    rule_run_of(file, rule, got, only, versions, host.raw_chars.get())
        .with_skipped(skipped_from(rule, host.skipped.take(), only))
}

/// `runs`, one shared group's, with every carrier (`raw_chars` Some, files known) given the sorted, deduplicated union
/// of the members' files. A rerun after an unknown check makes a second carrier, which gets the same union: a superset
/// of what that pass checked, never narrower.
fn carrier_union(mut runs: Vec<RuleRun>) -> Vec<RuleRun> {
    let mut union: Vec<RelPath> = runs.iter().filter_map(|run| run.files.as_deref()).flatten().cloned().collect();
    union.sort();
    union.dedup();
    for run in runs.iter_mut().filter(|run| run.raw_chars.is_some() && run.files.is_some()) {
        run.files = Some(union.clone());
    }
    runs
}
