use super::{cop_excludes, inspected_files, left_out, rubocop_probe, subfolder_configs, todo_why, with_rubocop_env};
use crate::entry::{run_plain, Entry};
use crate::failed::failed;
use crate::host::Host;
use crate::types::{Hit, Stop};
use ports::{Cmd, Output, ProcError};
use rules::{RelPath, Rule, NO_FILE_UNDER_PATHS_WHY};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn run_rubocop_with(
    read: &dyn Fn(&Path) -> Option<String>,
    entry: &Entry,
    rule: &Rule,
    folder: &Path,
    host: &Host,
) -> Result<Vec<Hit>, Stop> {
    reject_options(folder, read)?;
    let only = format!("--only={}", rule.check);
    let kept = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        let out = (host.run)(&with_rubocop_env(cmd.clone()))?;
        if cmd.args.iter().any(|arg| arg == only.as_str()) {
            kept.borrow_mut().push(out.stdout.clone());
        }
        Ok(out)
    };
    let hits = run_plain(entry, rule, folder, &Host { run: &run, ..*host })?;
    let mut unique = HashSet::new();
    let inspected: Vec<_> = kept.into_inner().iter().flat_map(|stdout| inspected_files(stdout))
        .filter(|path| unique.insert(path.clone())).collect();
    check_configs(&inspected, rule, folder, host, read)?;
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

fn reject_options(folder: &Path, read: &dyn Fn(&Path) -> Option<String>) -> Result<(), Stop> {
    let options = folder.join(".rubocop");
    if read(&options).is_some() {
        return Err(failed(format!(
            "{} gives rubocop options of its own; cctao runs rubocop with its own options only",
            options.display()
        )));
    }
    Ok(())
}

fn check_configs(
    inspected: &[RelPath],
    rule: &Rule,
    folder: &Path,
    host: &Host,
    read: &dyn Fn(&Path) -> Option<String>,
) -> Result<(), Stop> {
    let show = format!("--show-cops={}", rule.check);
    let config = rule.config.as_ref().map(|config| format!("--config={config}"));
    let mut args = vec![show.as_str(), "--debug"];
    args.extend(config.as_deref());
    let config_why = |dir: &Path| {
        let repo = rubocop_probe(&args, dir, host)?;
        if let Some(why) = todo_why(&repo, &rule.check, read) {
            return Ok(Some(why));
        }
        beyond_stock(&repo, &show, rule, dir, host)
    };
    if let Some(why) = config_why(folder)? {
        return Err(failed(why));
    }
    if rule.config.is_none() {
        for dir in subfolder_configs(inspected, rule, host.only, folder, &|path| read(path).is_some()) {
            reject_options(&dir, read)?;
            if let Some(why) = config_why(&dir)? {
                return Err(failed(format!(
                    "{} applies to files in the rule's paths: {why}",
                    dir.join(".rubocop.yml").display()
                )));
            }
        }
    }
    Ok(())
}

fn beyond_stock(repo: &str, show: &str, rule: &Rule, folder: &Path, host: &Host) -> Result<Option<String>, Stop> {
    let cops: Vec<&str> = rule.check.split(',').collect();
    if cops.iter().all(|cop| cop_excludes(repo, cop).is_empty()) {
        return Ok(None);
    }
    let stock = rubocop_probe(&[show, "--force-default-config"], folder, host)?;
    for cop in cops {
        let stock_excludes = cop_excludes(&stock, cop);
        if let Some(extra) = cop_excludes(repo, cop).into_iter().find(|entry| !stock_excludes.contains(entry)) {
            return Ok(Some(format!(
                "the repository's rubocop config excludes {extra} from {cop}, beyond rubocop's stock Exclude; exceptions go in the rule file"
            )));
        }
    }
    Ok(None)
}
