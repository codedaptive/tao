use super::nested_off_why;
use crate::covers::covers;
use crate::entry::{run_plain, Entry};
use crate::failed::failed;
use crate::held_text::held_text;
use crate::host::Host;
use crate::in_scope::in_scope;
use crate::no_script::no_script;
use crate::operand::operand;
use crate::swift_files::swift_files;
use crate::too_long::too_long;
use crate::types::{Hit, Stop};
use crate::unreadable_why::unreadable_why;
use crate::Uncertain;
use ports::Cmd;
use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) fn run_swiftlint(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let listed = swift_files(folder, host.ports)?;
    if let Some(stop) = no_script(rule, &listed) {
        return Err(stop);
    }
    let mut covered = listed;
    covered.retain(|file| rule.applies(&RelPath::from_path(file)));
    covered.sort_unstable();
    if rule.config.is_none() {
        let own = Path::new(".swiftlint.yml");
        if let Err(err) = held_text(&folder.join(own), host.ports.files) {
            return Err(failed(unreadable_why(own, &err)));
        }
    }
    let nested = if rule.config.is_none() && rule.params.is_empty() {
        nested_off_why(&covered, &rule.check, folder, &|path: &Path| host.ports.files.read_text(path)).map_err(failed)?
    } else {
        Vec::new()
    };
    let pick = format!("--only-rule={}", rule.check);
    let wrapped = |cmd: &Cmd| {
        if !cmd.args.iter().any(|arg| arg == pick.as_str()) {
            return (host.run)(cmd);
        }
        let mut check = cmd.clone();
        check.args.extend(covered.iter().map(|path| operand(path)));
        if let Some(err) = too_long(&check) {
            return Err(err);
        }
        (host.run)(&check)
    };
    let hits = run_plain(entry, rule, folder, &Host { run: &wrapped, ..*host })?;
    let checked: Vec<RelPath> =
        covered.iter().map(|file| RelPath::from_path(file)).filter(|file| in_scope(rule, file, host.only)).collect();
    let governs_checked = |config: &RelPath| {
        let dir = Path::new(config.as_str()).parent().map(RelPath::from_path);
        dir.is_some_and(|dir| checked.iter().any(|file| covers(&dir, file)))
    };
    let mut uncertain = host.uncertain.take();
    uncertain.extend(nested.into_iter().filter(|(path, _)| governs_checked(path)).map(|(path, why)| Uncertain {
        rule: rule.id.clone(), engine: rule.engine, path, why,
    }));
    host.uncertain.set(uncertain);
    Ok(hits)
}
