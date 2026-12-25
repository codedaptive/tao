use super::settings::rule_settings_file;
use super::{coded_hits, merged_cmd, parse_ruff, ruff_selects, RuffMerge, RUFF, RUFF_PROJECT};
use crate::check_batched::check_batched;
use crate::entry::{param_args, param_why, threshold_run};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, ParseError, Stop};
use crate::with_paths::with_paths;
use ports::Output;
use rules::Rule;
use std::path::Path;

fn plant_unread(path: &Path, files: &dyn ports::Files) -> Option<String> {
    let unread = std::cell::RefCell::new(None);
    let _ = super::settings::project_settings_of(path, &|file| match crate::held_text::held_text(file, files) {
        Ok(text) => text.ok_or(ports::FileError::NotFound),
        Err(err) => {
            unread.borrow_mut().get_or_insert_with(|| crate::unreadable_why::unreadable_why(file, &err));
            Err(err)
        }
    });
    unread.into_inner()
}

pub(crate) fn run_ruff_merged(rule: &Rule, folder: &Path, host: &Host, merge: &RuffMerge) -> Result<Vec<Hit>, Stop> {
    param_args(&RUFF, &rule.params).map_err(|err| failed(param_why(RUFF.name, err)))?;
    let unread = rule_settings_file(rule, folder, merge.found.as_deref())
        .and_then(|path| plant_unread(&path, host.ports.files));
    if let Some(why) = unread {
        return Err(failed(why));
    }
    let threshold = threshold_run(&RUFF, rule, folder, host.ports.files).map_err(failed)?;
    let given = usize::from(rule.config.is_some());
    let args = threshold.as_ref().map(|threshold| threshold.args.iter().skip(given).cloned().collect::<Vec<_>>());
    let (mut cmd, paths) = merged_cmd(
        rule, folder, host.only, merge, args.as_deref().unwrap_or_default(), host.ports.files,
    ).map_err(failed)?;
    cmd.env.extend(threshold.iter().flat_map(|threshold| threshold.env.iter().cloned()));
    let cwd = cmd.cwd.as_deref().unwrap_or(folder);
    let batches = check_batched(&paths, &|_, batch| with_paths(&cmd, batch), host, rule, &|_, out| {
        if let Some(said) = (RUFF.unknown)(out, &rule.check) {
            return Err(Stop::UnknownCheck { said });
        }
        match rule.id.as_str() {
            RUFF_PROJECT => project_hits(out, rule, cwd, folder, merge),
            _ => parse_ruff(out, &rule.check, cwd, folder),
        }
        .map_err(|err| parse_failed(out, err))
    })?;
    Ok(batches.into_iter().flatten().collect())
}

/// The `ruff-project` rule's hits: the codes its check selects and no Tao check selects, each `what` "<code> <message>".
fn project_hits(out: &Output, rule: &Rule, cwd: &Path, folder: &Path, merge: &RuffMerge) -> Result<Vec<Hit>, ParseError> {
    let taos = |code: &str| merge.tao_checks.iter().any(|check| ruff_selects(check, code));
    Ok(coded_hits(out, cwd, folder)?
        .into_iter()
        .filter(|(code, _)| ruff_selects(&rule.check, code) && !taos(code))
        .map(|(code, hit)| Hit { what: format!("{code} {}", hit.what), ..hit })
        .collect())
}
