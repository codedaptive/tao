use super::nested_off_why;
use crate::entry::{run_plain, Entry};
use crate::failed::failed;
use crate::held_text::held_text;
use crate::host::Host;
use crate::no_script::no_script;
use crate::operand::operand;
use crate::swift_files::swift_files;
use crate::too_long::too_long;
use crate::types::{Hit, Stop};
use crate::unreadable_why::unreadable_why;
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
    if rule.config.is_none() && rule.params.is_empty() {
        if let Some(why) = nested_off_why(&covered, &rule.check, folder, &|path: &Path| host.ports.files.read_text(path)) {
            return Err(failed(why));
        }
    }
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
    run_plain(entry, rule, folder, &Host { run: &wrapped, ..*host })
}
