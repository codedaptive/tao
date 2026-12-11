//! `group_silenced`: the settings-silenced entries of one group of ruff rules sharing a settings file. It writes a
//! stripped copy on the disk and runs ruff, so its test is ruff/integration/silenced_by_settings_tests.rs.

use super::{glob_paths, missing_of, rebased_silencer, silenced_cmd, silenced_of};
use super::{ProjectSettings, RuffMerge, SettingsSilenced, SilencedHit, Silencer, StrippedCopy};
use crate::ruff::{coded_hits, stop_text};
use crate::host::Host;
use crate::ran::ran;
use rules::{Finding, RelPath, Rule};
use std::path::Path;

/// The entries of the group of `rules` whose settings file is `path`: its silenced run and `silenced_of` over its missing
/// hits, or the first reason a count cannot be trusted. Its stripped copy is dropped on return.
pub(super) fn group_silenced(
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
            let paths = glob_paths(&rebased_silencer(silencer, folder, cwd), &hits, folder, only, config, cwd, host);
            first_err = first_err.take().or_else(|| paths.as_ref().err().cloned());
            matched.push((silencer.clone(), paths));
            matched.len() - 1
        });
        matched[at].1.as_ref().is_ok_and(|paths| paths.contains(file))
    };
    let entries = silenced_of(&missing, project, &merge.tao, rule_file, &mut glob_matches);
    first_err.map_or(Ok(entries), Err)
}
