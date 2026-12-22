//! `run_rubocop_with`: rubocop's flow for one rule, reading the folder's files through a given function: the check
//! run, then the probes that make a rule `Failed` when the repository's rubocop config hides a file or a cop from it.

use super::{cop_excludes, inspected_files, left_out, rubocop_probe, todo_why, with_rubocop_env};
use crate::entry::{run_plain, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::types::{Hit, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{Rule, NO_FILE_UNDER_PATHS_WHY};
use std::cell::RefCell;
use std::path::Path;

pub(crate) fn run_rubocop_with(
    read: &dyn Fn(&Path) -> Option<String>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    let options = folder.join(".rubocop");
    if read(&options).is_some() {
        return Err(failed(format!(
            "{} gives rubocop options of its own; cctao runs rubocop with its own options only",
            options.display()
        )));
    }
    let only = format!("--only={}", rule.check);
    let kept = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let out = (host.run)(&with_rubocop_env(cmd.clone()))?;
        if cmd.args.iter().any(|arg| arg == only.as_str()) {
            kept.replace(out.stdout.clone());
        }
        Ok(out)
    };
    let hits = run_plain(entry, rule, folder, &Host { run: &run, ..*host })?;
    let show = format!("--show-cops={}", rule.check);
    let config = rule.config.as_ref().map(|config| format!("--config={config}"));
    let mut args = vec![show.as_str(), "--debug"];
    args.extend(config.as_deref());
    let repo = rubocop_probe(&args, folder, host)?;
    if let Some(why) = todo_why(&repo, &rule.check, read) {
        return Err(failed(why));
    }
    beyond_stock(&repo, &show, rule, folder, host)?;
    let inspected = inspected_files(&kept.into_inner());
    let stock_list = rubocop_probe(&["--list-target-files", "--force-default-config", "."], folder, host)?;
    if let Some(path) = left_out(&stock_list, &inspected, rule, host.only) {
        return Err(failed(format!(
            "the repository's rubocop config (AllCops Exclude or Include) leaves out {path}, a file in the rule's paths; exceptions go in the rule file"
        )));
    }
    if !inspected.iter().any(|path| rule.applies(path)) {
        let why = if host.only.is_empty() { "no file rubocop inspects is in the rule's paths" } else { NO_FILE_UNDER_PATHS_WHY };
        return Err(Stop::NoFiles { why: why.to_string() });
    }
    Ok(hits)
}

/// Step 4: `Failed` for the first cop of `rule`'s check whose `Exclude` in `repo` (the repository's dump) holds an
/// entry the stock dump's does not. The stock dump is run only when some cop has an `Exclude` at all.
fn beyond_stock(repo: &str, show: &str, rule: &Rule, folder: &Path, host: &Host) -> Result<(), Stop> {
    let cops: Vec<&str> = rule.check.split(',').collect();
    if cops.iter().all(|cop| cop_excludes(repo, cop).is_empty()) {
        return Ok(());
    }
    let stock = rubocop_probe(&[show, "--force-default-config"], folder, host)?;
    for cop in cops {
        let stock_excludes = cop_excludes(&stock, cop);
        if let Some(extra) = cop_excludes(repo, cop).into_iter().find(|entry| !stock_excludes.contains(entry)) {
            return Err(failed(format!(
                "the repository's rubocop config excludes {extra} from {cop}, beyond rubocop's stock Exclude; exceptions go in the rule file"
            )));
        }
    }
    Ok(())
}
