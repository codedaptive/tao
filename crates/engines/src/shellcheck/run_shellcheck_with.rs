use super::{read_shellcheck, shellcheck_cmd};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::fits_or_stop::fits_or_stop;
use crate::host::Host;
use crate::in_scope::in_scope;
use crate::no_script::no_script;
use crate::parse_failed::parse_failed;
use crate::read_code_list::read_code_list;
use crate::types::{Hit, Stop};
use crate::Skipped;
use rules::{RelPath, Rule};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub(crate) fn run_shellcheck_with(
    codes: &str,
    list: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let code_list = read_code_list(codes).map_err(|e| Stop::Failed {
        code: None,
        stderr: format!("cctao's list of {} codes cannot be read: {e}", entry.name),
    })?;
    let files = list(folder)?;
    if let Some(stop) = no_script(rule, &files) {
        return Err(stop);
    }
    if !code_list.codes.contains(&rule.check.as_str()) {
        let (check, name, version) = (&rule.check, entry.name, code_list.version);
        let said = format!("{check} is not in cctao's list of {name} codes (taken from {name} {version})");
        return Err(Stop::NotListed { said });
    }
    let cmd = shellcheck_cmd(rule.config.as_deref(), &files, folder);
    fits_or_stop(&cmd)?;
    let out = check_run(&cmd, host, rule)?;
    let (hits, unparsed) = read_shellcheck(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))?;
    if !unparsed.is_empty() {
        record_skips(host, rule, &files, unparsed, out.code)?;
    }
    Ok(hits)
}

fn record_skips(
    host: &Host,
    rule: &Rule,
    files: &[PathBuf],
    unparsed: Vec<(RelPath, String)>,
    code: Option<i32>,
) -> Result<(), Stop> {
    let mut skipped = host.skipped.take();
    skipped.extend(unparsed.iter().map(|(path, why)| Skipped {
        rule: rule.id.clone(), engine: rule.engine, path: path.clone(), why: why.clone(),
    }));
    host.skipped.set(skipped);

    let scoped: HashSet<_> = files.iter()
        .map(|script| RelPath::from_path(script))
        .filter(|path| in_scope(rule, path, host.only))
        .collect();
    let broken: Vec<_> = unparsed.into_iter().filter(|(path, _)| scoped.contains(path)).collect();
    if scoped.is_empty() || broken.len() != scoped.len() {
        return Ok(());
    }
    let reasons = broken.iter().map(|(path, why)| format!("{}: {why}", path.as_str())).collect::<Vec<_>>();
    Err(Stop::Failed {
        code,
        stderr: format!("shellcheck could not parse any script the rule checks, so nothing was checked: {}", reasons.join("; ")),
    })
}
