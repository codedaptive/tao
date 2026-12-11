use super::{read_shellcheck, shellcheck_cmd};
use crate::check_run::check_run;
use crate::covers::covers;
use crate::entry::Entry;
use crate::host::Host;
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
    let out = check_run(&shellcheck_cmd(rule.config.as_deref(), &files, folder), host)?;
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
    let broken: HashSet<_> = unparsed.iter().map(|(path, _)| path).collect();
    let mut scoped = files.iter()
        .map(|script| RelPath::new(&script.to_string_lossy()))
        .filter(|path| rule.applies(path))
        .filter(|path| host.only.is_empty() || host.only.iter().any(|entry| covers(entry, path)));
    if scoped.all(|path| broken.contains(&path)) {
        let reasons = unparsed.iter().map(|(path, why)| format!("{}: {why}", path.as_str())).collect::<Vec<_>>();
        return Err(Stop::Failed {
            code,
            stderr: format!("shellcheck could not parse any script the rule checks, so nothing was checked: {}", reasons.join("; ")),
        });
    }
    let mut skipped = host.skipped.take();
    skipped.extend(unparsed.into_iter().map(|(path, why)| Skipped { rule: rule.id.clone(), engine: rule.engine, path, why }));
    host.skipped.set(skipped);
    Ok(())
}
