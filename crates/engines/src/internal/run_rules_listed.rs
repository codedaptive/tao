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

/// Each rule's run, in rule-file order, `files` being the tracked and untracked-not-ignored files of the rule file's
/// folder relative to it (None when git could not list them), `scripts` the shell scripts among them (`shell_files`;
/// None when not listed), `hits` being one rule's flow (`engine_hits` in production, for ruff `flow_ready` then `run_ruff_merged`). Each rule is settled in one
/// order, the first that applies deciding it:
/// 1. a rule `refused` refuses (its check, or a param its engine does not take) is its `Failed` through
///    `rule_run_of`, with no count and no `no_files` flag, whatever its files: no run could make it clean;
/// 2. with a listing, a rule that `no_file_match` says matches none of the files: no findings, no count, `no_files`
///    set to `NO_FILE_MATCH_WHY`; with no listing no rule is settled so;
/// 2a. with a listing and a non-empty `only`, a rule that `no_file_under` says has no file under the paths, whatever
///    its engine, settled as 2 with `no_files` set to `NO_FILE_UNDER_PATHS_WHY`. Inside `hits`, `engine_hits` then
///    settles a rule none of whose files in scope is one its engine checks (ShellCheck and each engine `engine_keep`
///    names; cargo-audit by its Cargo.lock), as `Stop::NoFiles`, before availability;
/// 2b. inside `hits`, a rule with `only_with_base` and no `host.base`: `engine_hits` (`flow_ready`) gives it `Stop::NotAvailable`
///    with `rules::ONLY_WITH_BASE_WHY`, so its run is `NotAvailable` with cause `Other` and no count;
/// 3. an engine that is not available, whose version is in no tested line and not above the newest, or was not read
///    (`tested_why`), or is older than the release its list of codes was taken from (`list_floor`), inside `hits`;
/// 4. the run, inside `hits`.
///
/// Nothing runs or is looked up for a rule settled by 1, 2 or 2a, not even its engine's availability, and it joins
/// no shared group, so no shared run's union holds its check. A rule settled inside `hits` before its check runs (a
/// `Stop::NoFiles`, 2b, 3) never runs its check, and its check is never put in a shared run: `run_group`'s probe pass
/// stops it before its check run. The other rules are split into groups that can share one engine run (`groups_of`):
/// a group of one runs alone through `hits`, its count read from `host.raw_chars`, cleared before it runs; a larger
/// group runs through `run_group`, which gives `hits` each rule's own host. The host they run with is `host` with
/// `Host::only` set to the paths given (`paths_given`: `only` cut to the entries holding a listed file), which an
/// engine that narrows runs on; a rule that `runs_apart` runs alone with `only` empty, over the folder. Each rule's
/// flow result becomes its run through `rule_run_of`, its findings cut to `only` whatever ran.
///
/// Each run carries the files it checked (`RuleRun::files`): empty for a rule settled by 1, 2 or 2a, and for every
/// rule when `folder` is unresolved, since then nothing ran; for every other rule, `checked_files` of its own rule and
/// run over `files` and `scripts`, cut to the paths given when the rule `narrows` (for clippy and golangci-lint, the
/// files of the packages holding them; for ruff, the files under the folders it was given) and whole otherwise
/// (a pylint check that runs apart, and a gitleaks rule given a path that holds its own settings, run over the
/// folder, so list the folder's); a run with no listing keeps `None`,
/// except cargo-audit's, which lists its Cargo.lock from disk whatever git lists. In a shared group each member gets
/// its own files, but the carrier, the member its shared run's characters are counted on (`raw_chars` Some), gets the
/// sorted, deduplicated union of every member's listed files, a superset of what the counted run checked, never
/// narrower (`carrier_union`); a carrier whose own files are `None` keeps `None`, and a group counted on none has no
/// carrier.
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
            Some(files) if no_file_under(rule, files, only) => Some(NO_FILE_UNDER_PATHS_WHY),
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
    // With the folder unresolved no rule ran anything, so each run checked no file.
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
