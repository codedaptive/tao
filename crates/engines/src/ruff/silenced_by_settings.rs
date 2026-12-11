//! `silenced_by_settings`: what the ruff settings of either side silenced in one check. It reads the settings and
//! writes stripped copies on the disk, so its test is ruff/integration/silenced_by_settings_tests.rs.

use super::{coded_hits, glob_paths, ruff_merge_of, ruff_selects, silenced_cmd, silenced_of, stop_text};
use super::{ProjectSettings, RuffMerge, SettingsSilenced, SilencedHit, Silencer, SilencerSource, StrippedCopy, RUFF_PROJECT};
use crate::check_host::check_host;
use crate::covers::covers;
use crate::host::Host;
use crate::ran::ran;
use crate::rule_folder::rule_folder;
use crate::types::{CheckedRules, Hit};
use rules::{Engine, Finding, RelPath, Rule, RuleFile, RuleOutcome, SettingsWin};
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// What the settings silenced in the check whose runs are `checked`, run through the production host; `Err` with the
/// reason when a count cannot be trusted (`silenced_by_settings_with`).
pub fn silenced_by_settings(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
) -> Result<Vec<SettingsSilenced>, String> {
    silenced_by_settings_with(file, rule_file, repo, only, checked, &check_host(None, &Cell::new(None)))
}

/// What the project's and Tao's ruff silencers took out of the check whose runs are `checked`, made from `file` (with
/// `ruff-project` when cli added it) narrowed to `only` in `repo`; `rule_file` is the rule file's path as the check
/// names it, the `file` of Tao's entries (SPEC-engine-settings `settings_silenced`). The merge is read as the check
/// read it (`ruff_merge_of`, the rule file's folder, the repository's top). The ruff rules whose run gave findings
/// (not `no_files`) are grouped by their settings file S (the rule's config, else the one found, else none), in rule
/// order; a group with no silencer on either side makes no run and adds nothing. Each other group makes one silenced
/// run (`silenced_cmd`, every check of the group) in S's folder (the rule file's when there is no S), with `--config=`
/// a new stripped copy of S's settings when they hold a silencer, S itself when they hold none. It runs through `ran`,
/// not `check_run`: it is no rule's check run and is not counted. `silenced_of` then attributes each group's missing
/// hits (`missing_of`) to its silencers, a per-file one's glob asked of ruff once per silencer (`glob_paths`). Project
/// entries come first, then Tao's, each in group order. The stripped copies are removed before it returns.
///
/// `Err`, and no entries, when a count cannot be trusted: the rule file's folder does not resolve (`cannot resolve the
/// rule file's folder <path>: <err>`); a group's settings did not read (the read error); its stripped copy cannot be
/// written (`cannot make the stripped copy of the ruff settings <S>: <err>`); its silenced run or a glob run stops
/// (`stop_text`) or prints what `coded_hits` cannot read (its why).
pub(crate) fn silenced_by_settings_with(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
    host: &Host,
) -> Result<Vec<SettingsSilenced>, String> {
    let folder = rule_folder(file, repo)
        .map_err(|err| format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()))?;
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, Some(&folder), &top);
    // Each settings file in first use, with its ruff rules that gave findings and those findings.
    let mut groups: Vec<(Option<PathBuf>, Vec<(&Rule, &[Finding])>)> = Vec::new();
    for rule in file.rules.iter().filter(|rule| rule.engine == Engine::Ruff) {
        let run = checked.runs.iter().find(|run| run.rule == rule.id && run.no_files.is_none());
        let Some(RuleOutcome::Findings(findings)) = run.map(|run| &run.outcome) else { continue };
        let path = rule.config.as_deref().map(|config| folder.join(config)).or_else(|| merge.found.clone());
        match groups.iter_mut().find(|(seen, _)| *seen == path) {
            Some((_, rules)) => rules.push((rule, findings)),
            None => groups.push((path, vec![(rule, findings)])),
        }
    }
    let mut silenced = Vec::new();
    for (path, rules) in &groups {
        silenced.extend(group_silenced(path.as_deref(), rules, &folder, only, &merge, rule_file, host)?);
    }
    silenced.sort_by_key(|entry| entry.source == SilencerSource::Tao);
    Ok(silenced)
}

/// The entries of the group of `rules` whose settings file is `path`: its silenced run and `silenced_of` over its missing
/// hits, or the first reason a count cannot be trusted. Its stripped copy is dropped on return.
fn group_silenced(
    path: Option<&Path>,
    rules: &[(&Rule, &[Finding])],
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    rule_file: &Path,
    host: &Host,
) -> Result<Vec<SettingsSilenced>, String> {
    let settings: Option<&ProjectSettings> = match path.map(|path| merge.settings.iter().find(|(file, _)| file == path)) {
        Some(Some((_, read))) => Some(read.as_ref().map_err(String::clone)?),
        Some(None) => return Ok(Vec::new()),
        None => None,
    };
    let project = settings.map_or(&[][..], |settings| settings.silencers.as_slice());
    if project.is_empty() && merge.tao.is_empty() {
        return Ok(Vec::new());
    }
    let read = |file: &Path| std::fs::read_to_string(file).ok();
    let copy = settings.filter(|_| !project.is_empty()).map(|settings| {
        let why = |err| format!("cannot make the stripped copy of the ruff settings {}: {err}", settings.path.display());
        StrippedCopy::write(settings, &read).map_err(why)
    });
    let copy = copy.transpose()?;
    let config = copy.as_ref().map(|copy| copy.path.as_path()).or(path);
    let cwd = path.and_then(Path::parent).unwrap_or(folder);
    let checks: Vec<&str> = rules.iter().map(|(rule, _)| rule.check.as_str()).collect();
    let cmd = silenced_cmd(&checks, folder, only, config, cwd, &[]);
    let out = ran(&cmd, host).map_err(stop_text)?;
    let hits = coded_hits(&out, cwd, folder).map_err(|err| err.why)?;
    let missing: Vec<SilencedHit> =
        rules.iter().flat_map(|(rule, findings)| missing_of(rule, findings, &hits, only, merge)).collect();
    let mut matched: Vec<(Silencer, Result<Vec<RelPath>, String>)> = Vec::new();
    let mut first_err: Option<String> = None;
    let mut glob_matches = |silencer: &Silencer, file: &RelPath| {
        let at = matched.iter().position(|(seen, _)| seen == silencer).unwrap_or_else(|| {
            let paths = glob_paths(silencer, &hits, folder, only, config, cwd, host);
            first_err = first_err.take().or_else(|| paths.as_ref().err().cloned());
            matched.push((silencer.clone(), paths));
            matched.len() - 1
        });
        matched[at].1.as_ref().is_ok_and(|paths| paths.contains(file))
    };
    let entries = silenced_of(&missing, project, &merge.tao, rule_file, &mut glob_matches);
    first_err.map_or(Ok(entries), Err)
}

/// The hits of `silenced` that `rule`'s reported `findings` lack: those whose code its check selects (for
/// `ruff-project`, and no Tao check selects, as its run kept them), in `only` when it is not empty, in a file the
/// rule applies to; a finding holds a hit when path, line, column and message are the same (a `ruff-project`
/// finding's message is ruff's, `ruff_project_fixed` having moved its code to the fix).
fn missing_of(rule: &Rule, findings: &[Finding], silenced: &[(String, Hit)], only: &[RelPath], merge: &RuffMerge) -> Vec<SilencedHit> {
    let project_rule = rule.id == RUFF_PROJECT;
    let taos = |code: &str| merge.tao_checks.iter().any(|check| ruff_selects(check, code));
    let held = |hit: &Hit| {
        findings.iter().any(|f| f.path == hit.path && f.line == hit.line && f.col == hit.col && f.what == hit.what)
    };
    silenced
        .iter()
        .filter(|(code, hit)| {
            ruff_selects(&rule.check, code)
                && !(project_rule && taos(code))
                && (only.is_empty() || only.iter().any(|entry| covers(entry, &hit.path)))
                && rule.applies(&hit.path)
                && !held(hit)
        })
        .map(|(code, hit)| SilencedHit {
            rule: rule.id.clone(),
            code: code.clone(),
            path: hit.path.clone(),
            project_side: merge.settings_win == SettingsWin::Project || project_rule,
        })
        .collect()
}
