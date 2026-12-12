//! `run_ruff_merged`: the hits of one ruff rule, run under the merge with the project's ruff settings.

use super::{coded_hits, merged_cmd, parse_ruff, ruff_selects, RuffMerge, RUFF, RUFF_PROJECT};
use crate::check_run::check_run;
use crate::entry::{param_args, param_why, threshold_run};
use crate::failed::failed;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, ParseError, Stop};
use procio::Output;
use rules::Rule;
use std::path::Path;

/// The hits of ruff rule `rule` under `folder` (canonical), as `run_plain` gives a rule's hits, with `merged_cmd`'s
/// command in place of `entry_cmd`'s:
/// 1. params `param_args` cannot use are `Failed` with `param_why`'s text; a threshold `threshold_run` refuses or
///    cannot write is `Failed` with its text;
/// 2. the check run, through `check_run` so it is counted and a shared run replays it:`merged_cmd` with the
///    threshold's arguments, less its first when the rule has a config (that one is the rule's config, which
///    `merged_cmd` passes itself), narrowed to `host.only`, with the threshold's environment added; the threshold is
///    removed right after the run. A command `merged_cmd` cannot give (its stripped copy was not made, or under
///    settings_win tao its settings did not read) is `Failed` with its text, before anything runs;
/// 3. ruff saying it does not know the check (`RUFF.unknown`) is `UnknownCheck` with its words;
/// 4. the reader, from the folder the command ran in: the `ruff-project` rule keeps each code its check selects that
///    no Tao check (`merge.tao_checks`) selects, with the code first in `what` (`ruff_project_fixed` moves it to the
///    fix), so a project code is reported once, by `ruff-project`, however many runs print it; any other rule reads
///    through `parse_ruff`, keeping the codes its check selects (a code its own config file selects is not its).
///    Output it cannot read is `parse_failed`'s `Failed`.
pub(crate) fn run_ruff_merged(rule: &Rule, folder: &Path, host: &Host, merge: &RuffMerge) -> Result<Vec<Hit>, Stop> {
    param_args(&RUFF, &rule.params).map_err(|err| failed(param_why(RUFF.name, err)))?;
    let threshold = threshold_run(&RUFF, rule, folder).map_err(failed)?;
    let given = usize::from(rule.config.is_some());
    let args = threshold.as_ref().map(|threshold| threshold.args.iter().skip(given).cloned().collect::<Vec<_>>());
    let mut cmd = merged_cmd(rule, folder, host.only, merge, args.as_deref().unwrap_or_default()).map_err(failed)?;
    cmd.env.extend(threshold.iter().flat_map(|threshold| threshold.env.iter().cloned()));
    let ran = check_run(&cmd, host, rule);
    drop(threshold);
    let out = ran?;
    if let Some(said) = (RUFF.unknown)(&out, &rule.check) {
        return Err(Stop::UnknownCheck { said });
    }
    let cwd = cmd.cwd.as_deref().unwrap_or(folder);
    let read = match rule.id.as_str() {
        RUFF_PROJECT => project_hits(&out, rule, cwd, folder, merge),
        _ => parse_ruff(&out, &rule.check, cwd, folder),
    };
    read.map_err(|err| parse_failed(&out, err))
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
