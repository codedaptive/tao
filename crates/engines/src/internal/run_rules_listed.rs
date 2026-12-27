use crate::checked_files::checked_files;
use crate::failed::failed;
use crate::groups_of::groups_of;
use crate::host::Host;
use crate::listing_failed::listing_failed;
use crate::narrows::narrows;
use crate::no_file_match::{no_file_match, NO_FILE_MATCH_WHY};
use crate::no_file_under::no_file_under;
use crate::paths_given::paths_given;
use crate::reads_fn::ReadsFn;
use crate::refused::refused;
use crate::rule_run_of::rule_run_of;
use crate::run_group::run_group;
use crate::runs_apart::runs_apart;
use crate::types::{EngineVersion, HitsFn, RuleRun, Stop};
use rules::{Engine, RelPath, Rule, RuleFile, RuleOutcome, NO_FILE_UNDER_PATHS_WHY};
use std::path::Path;

pub(crate) fn run_rules_listed(
    file: &RuleFile,
    folder: Result<&Path, &Stop>,
    only: &[RelPath],
    host: &Host,
    versions: &[EngineVersion],
    files: Result<Option<&[RelPath]>, &Stop>,
    scripts: Result<Option<&[RelPath]>, &Stop>,
    hits: &HitsFn<'_>,
    reads: &ReadsFn<'_>,
) -> Vec<RuleRun> {
    let host = &Host { settings: &file.refusal_overrides, ..*host };
    let mut runs: Vec<(usize, RuleRun)> = Vec::new();
    let mut running: Vec<usize> = Vec::new();
    for (at, rule) in file.rules.iter().enumerate() {
        match before_run(file, rule, folder.ok(), only, versions, files, scripts, host.ports.files) {
            Some(run) => runs.push((at, run.with_files(Vec::new()).with_reads(Vec::new()))),
            None => running.push(at),
        }
    }
    let files = files.ok().flatten();
    let scripts = scripts.ok().flatten();
    let rules: Vec<Rule> = running.iter().map(|at| file.rules[*at].clone()).collect();
    let given = paths_given(only, files);
    let narrowed = Host { only: &given, ..*host };
    let apart = Host { only: &[], ..*host };
    let with_checked = |rule: &Rule, run: RuleRun| {
        let Ok(dir) = folder else { return run.with_files(Vec::new()).with_reads(Vec::new()) };
        let cut: &[RelPath] = if narrows(rule, folder, &given, host.ports.files) { &given } else { &[] };
        let Some(checked) = checked_files(rule, &run, files, scripts, cut) else { return run };
        let other = if run.no_files.is_some() || matches!(run.outcome, RuleOutcome::NotAvailable { .. }) {
            Vec::new()
        } else {
            match reads(rule, dir, &checked) {
                Ok(other) => other,
                Err(why) => {
                    return rule_run_of(file, rule, Err(failed(why)), only, versions, run.raw_chars)
                        .with_skipped(run.skipped)
                        .with_uncertain(run.uncertain)
                        .with_files(checked);
                }
            }
        };
        run.with_files(checked).with_reads(other)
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
    hits: &HitsFn<'_>,
) -> RuleRun {
    use super::skipped_from::skipped_from;

    host.raw_chars.set(None);
    host.skipped.set(Vec::new());
    host.uncertain.set(Vec::new());
    let got = hits(rule, folder, host);
    rule_run_of(file, rule, got, only, versions, host.raw_chars.get())
        .with_skipped(skipped_from(rule, host.skipped.take(), only))
        .with_uncertain(host.uncertain.take())
}

fn carrier_union(mut runs: Vec<RuleRun>) -> Vec<RuleRun> {
    let mut files: Vec<_> = runs.iter().filter_map(|run| run.files.as_deref()).flatten().cloned().collect();
    files.sort();
    files.dedup();
    let mut reads: Vec<_> = runs.iter().filter_map(|run| run.reads.as_deref()).flatten()
        .filter(|path| files.binary_search(path).is_err()).cloned().collect();
    reads.sort();
    reads.dedup();
    for run in runs.iter_mut().filter(|run| run.raw_chars.is_some() && run.files.is_some()) {
        run.files = Some(files.clone());
        if run.reads.is_some() {
            run.reads = Some(reads.clone());
        }
    }
    runs
}

fn before_run(
    file: &RuleFile,
    rule: &Rule,
    folder: Option<&Path>,
    only: &[RelPath],
    versions: &[EngineVersion],
    files: Result<Option<&[RelPath]>, &Stop>,
    scripts: Result<Option<&[RelPath]>, &Stop>,
    file_port: &dyn ports::Files,
) -> Option<RuleRun> {
    let failed = |stop| Some(rule_run_of(file, rule, Err(stop), only, versions, None));
    if let (Engine::AstGrep, Some(dir)) = (rule.engine, folder) {
        if let Err(stop) = crate::ast_grep::sgconfig_refusal(dir, file_port) {
            return failed(stop);
        }
    }
    if let Some(stop) = refused(rule, &file.refusal_overrides) {
        return failed(stop);
    }
    let why = match (files, scripts) {
        _ if rule.scope.excludes_every_path() => NO_FILE_MATCH_WHY,
        (Err(stop), _) => return failed(listing_failed(rule, stop)),
        (_, Err(stop)) if rule.engine == Engine::ShellCheck => return failed(listing_failed(rule, stop)),
        (Ok(Some(paths)), _) if no_file_match(rule, paths) => NO_FILE_MATCH_WHY,
        (Ok(Some(paths)), _) if no_file_under(rule, paths, scripts.ok().flatten(), only, folder, file_port, &file.refusal_overrides) => {
            NO_FILE_UNDER_PATHS_WHY
        }
        _ => return None,
    };
    Some(RuleRun::new(rule.id.clone(), rule.engine, RuleOutcome::Findings(Vec::new()), None).with_no_files(why))
}
