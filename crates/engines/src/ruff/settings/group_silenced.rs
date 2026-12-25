use super::{glob_paths, missing_of, rebased_silencer, rebased_tao, silenced_cmd, silenced_of};
use super::{ProjectSettings, RuffMerge, SettingsSilenced, SilencedHit, Silencer, SilencerSource, StrippedCopy};
use crate::ruff::coded_hits;
use crate::host::Host;
use crate::ran::ran;
use crate::stop_text::stop_text;
use rules::{Finding, RelPath, Rule};
use std::path::Path;

pub(super) fn group_silenced(
    path: Option<&Path>,
    rules: &[(&Rule, &[Finding])],
    folder: &Path,
    only: &[RelPath],
    merge: &RuffMerge,
    rule_file: &Path,
    host: &Host,
) -> Result<Vec<SettingsSilenced>, String> {
    let settings: Option<&ProjectSettings> = match path {
        Some(path) => {
            if let Some((_, why)) = merge.unreadable.iter().find(|(file, _)| file == path) {
                return Err(why.clone());
            }
            let Some((_, read)) = merge.settings.iter().find(|(file, _)| file == path) else {
                return Err(format!("the ruff settings {} were not read in this check", path.display()));
            };
            Some(read.as_ref().map_err(String::clone)?)
        }
        None => None,
    };
    let project = settings.map_or(&[][..], |settings| settings.silencers.as_slice());
    if project.is_empty() && merge.tao.is_empty() {
        return Ok(Vec::new());
    }
    let cwd = path.and_then(Path::parent).unwrap_or(folder);
    rebased_tao(&merge.tao, folder, cwd)?;
    let copy = settings.filter(|_| !project.is_empty()).map(|settings| {
        let why = |err| {
            format!("cannot make the stripped copy of the ruff settings {}: {err}", settings.path.display())
        };
        StrippedCopy::write(settings, &merge.texts, host.ports.files).map_err(why)
    });
    let copy = copy.transpose()?;
    let config = copy.as_ref().map(|copy| copy.path.as_path()).or(path);
    let checks: Vec<&str> = rules.iter().map(|(rule, _)| rule.check.as_str()).collect();
    let commands = silenced_cmd(&checks, folder, only, config, cwd, &[], host.ports.files);
    let mut hits = Vec::new();
    for cmd in commands {
        let out = ran(&cmd, host).map_err(stop_text)?;
        hits.extend(coded_hits(&out, cwd, folder).map_err(|err| err.why)?);
    }
    let missing: Vec<SilencedHit> =
        rules.iter().flat_map(|(rule, findings)| missing_of(rule, findings, &hits, only, merge)).collect();
    let mut matched: Vec<(Silencer, Result<Vec<RelPath>, String>)> = Vec::new();
    let mut first_err: Option<String> = None;
    let mut glob_matches = |silencer: &Silencer, file: &RelPath| {
        let at = matched.iter().position(|(seen, _)| seen == silencer).unwrap_or_else(|| {
            let paths = match silencer.source {
                SilencerSource::Project => glob_paths(silencer, &hits, folder, only, config, cwd, host),
                SilencerSource::Tao => rebased_silencer(silencer, folder, cwd)
                    .and_then(|rebased| glob_paths(&rebased, &hits, folder, only, config, cwd, host)),
            };
            first_err = first_err.take().or_else(|| paths.as_ref().err().cloned());
            matched.push((silencer.clone(), paths));
            matched.len() - 1
        });
        matched[at].1.as_ref().is_ok_and(|paths| paths.contains(file))
    };
    let entries = silenced_of(&missing, project, &merge.tao, rule_file, &mut glob_matches);
    first_err.map_or(Ok(entries), Err)
}
