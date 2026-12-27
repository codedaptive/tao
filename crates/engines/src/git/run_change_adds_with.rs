use super::{change_adds_hit, read_change_adds};
use crate::entry::{param_why, Entry};
use crate::host::Host;
use crate::in_scope::in_scope;
use crate::rule_params::rule_params;
use crate::types::{Hit, Stop};
use rules::{RelPath, Rule, ONLY_WITH_BASE_WHY};
use std::path::Path;

pub(crate) fn run_change_adds_with(
    read: &dyn Fn(&Path, &str, &dyn Fn(&RelPath) -> bool) -> Result<(Vec<(RelPath, Vec<(u32, String)>)>, Vec<RelPath>), Stop>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let ca = read_change_adds(&rule_params(rule))
        .map_err(|err| Stop::Failed { code: None, stderr: param_why(entry.name, err) })?;
    let Some(base) = host.base else {
        return Err(Stop::NotAvailable { why: ONLY_WITH_BASE_WHY.to_string() });
    };
    let (files, paths) = read(folder, base, &|path| rule.applies(path) && ca.changed.matches(path))?;
    let mut uncertain = host.uncertain.take();
    uncertain.extend(paths.into_iter().filter(|path| in_scope(rule, path, host.only)).map(|path| crate::Uncertain {
        rule: rule.id.clone(),
        engine: rule.engine,
        path,
        why: "git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so the change check saw none in it".into(),
    }));
    host.uncertain.set(uncertain);
    Ok(change_adds_hit(rule, &ca, &files))
}
