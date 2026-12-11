//! `run_check`: `cctao check`, from finding the rule file to the report and its exit code.

use super::append_telemetry::append_telemetry;
use super::check_report::check_report;
use super::discover_rule_file::discover_rule_file;
use super::only_paths::only_paths;
use super::report_engines::report_engines;
use super::resolve_base::resolve_base;
use super::select_rules::select_rules;
use super::session_counts::session_counts;
use super::write_check_json::write_check_json;
use super::write_check_text::write_check_text;
use super::write_failure::write_failure;
use super::write_newer_warnings::write_newer_warnings;
use super::write_problems::write_problems;
use super::{BaseError, CheckWorld};
use crate::home_files::{append_session_keys, pick_session, read_user_config, savings_line_on, TelemetryRun};
use crate::{append_savings_log, check_json, exit_code, failed_tails, next_step, savings_log_line, CheckArgs, UsageError};
use engines::NotAvailableCause;
use report::{ApprovalCheck, Oid};
use rules::RuleFile;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

/// exit 5's next step when a rule failed on the base: `--added-lines` checks the change without the base run.
const BASE_FAILED_FIX: &str = "see the engine output above; --added-lines checks the change without running the base";

/// Finds and reads the rule file, keeps the rules and not-applicable rules of `--kind`, turns the paths into paths
/// under the rule file's folder and resolves `--base` before any engine runs; then runs the rules, given the base
/// commit when `--base` is given, and prints the report (`check_report`): with `--base` alone by the comparison, the
/// rules with findings run again on the base commit; with `--added-lines` too by the added lines. A rule that failed
/// or was not available on the base is a failed rule (exit 5), and `next:` adds that `--added-lines` checks the
/// change without running the base. The report carries the engines found for the rule file's folder, each with its
/// version or none and whether engines tested it; each engine newer than tested gets one warning line on `err`
/// (`engines::newer_warning`'s text), and stdout and the exit code are unchanged. The report also carries the rules
/// the engines found no file for, and the approval check: with `--base`, `approvals`
/// judges each exception the change brings (a git error or an unreadable base rule file is a usage error, exit 2; the
/// base rule file's problems are listed labelled `<path> (at <rev>)`, exit 2); without one nothing is checked. Text is
/// report's text, each failed rule's stderr tail and a `next:` line; JSON is one object carrying `exit`, `next` and
/// `saved`. Returns the report's exit code.
///
/// The user's config (`read_user_config`) is read once. Its `state` off means recording off: no session is taken,
/// so nothing is counted (`saved` has every chars 0), and no savings log line, session keys or telemetry line is
/// written. A config it cannot use prints `cctao: ignoring ~/.config/cctao/config.toml: <why>` on `err` once a report
/// is printed, and the defaults (recording on, `savings_line` not set) are used. With recording on, every engine run
/// counts with no session, and once per session with one (`pick_session`, `session_counts`); the text opens with the
/// tokens-saved line when one was counted and the line is on (`savings_line_on`); when one was counted, a line goes
/// to the savings log (the rule file's folder, absolute, and the session or null) and, with a session, the new runs'
/// keys to its store, both within `world.bound` at `world.now`. After printing, with a HEAD that names a commit, one line goes to the telemetry file under the home
/// folder (`append_telemetry`). A rule file that cannot be found, a path outside its folder, a base that does not
/// resolve or a report that cannot be built is a usage error on `err` (and, under `--json`, an `{"error", "exit",
/// "next"}` object on `out`); a rule file with problems lists them on `out`. Both exit 2 and write nothing under the
/// home folder. Write errors are ignored: a closed pipe is not cctao's failure.
pub fn run_check(args: &CheckArgs, cwd: &Path, world: &CheckWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let path = match discover_rule_file(args.rules.as_deref(), cwd, &|| (world.toplevel)(cwd), world.exists) {
        Ok(path) => path,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let rf = match (world.read)(&path) {
        Ok(rf) => select_rules(&rf, args.kind),
        Err(problems) => return write_problems(&path, &problems, args.json, out),
    };
    let only = match only_paths(&args.paths, cwd, &rf.folder) {
        Ok(only) => only,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let base = match resolve_base(args.base.as_deref(), &rf.folder, world) {
        Ok(base) => base,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let check = match approval_check(args.base.as_deref(), &path, &rf, base.as_ref().map(|(_, oid)| oid), world) {
        Ok(check) => check,
        Err(BaseError::Usage(e)) => return write_failure(&e, args.json, out, err),
        Err(BaseError::Problems(label, problems)) => return write_problems(&label, &problems, args.json, out),
    };
    let checked = (world.run_rules)(&rf, cwd, &only, base.as_ref().map(|(_, oid)| oid.as_str()));
    let folder = cwd.join(&rf.folder);
    let home = (world.home)();
    let config = read_user_config(home.as_deref());
    let recording = config.as_ref().map_or(true, |config| config.state);
    let session = pick_session(world.env).filter(|_| recording);
    let (counts, keys) = session_counts(&checked.runs, &rf, &folder, home.as_deref(), session.as_deref(), recording);
    let causes: HashMap<String, NotAvailableCause> =
        checked.runs.iter().filter_map(|r| Some((r.rule.clone(), r.not_available_cause?))).collect();
    let base_at = base.as_ref().map(|(top, oid)| (top.as_path(), oid));
    let (mut report, base_failed) =
        match check_report(world, &rf, (cwd, &only), base_at, args.added_lines, checked.runs, &check) {
            Ok(built) => built,
            Err(r) => {
                let e = UsageError {
                    what: format!("cannot build the report: {r}"),
                    fix: "Check that the rule file's folder is inside the repository and git runs here.".to_string(),
                };
                return write_failure(&e, args.json, out, err);
            }
        };
    report.engines = report_engines(checked.engines, &|engine| (world.availability)(engine, &folder));
    write_newer_warnings(&report.engines, err);
    let exit = exit_code(&report);
    let pairs: Vec<_> = report.not_available.iter().map(|na| (na, causes.get(&na.rule).copied())).collect();
    let next = next_step(exit, base_failed.then_some(BASE_FAILED_FIX), &path, &pairs, args.json);
    if let Err(why) = &config {
        let _ = writeln!(err, "cctao: ignoring ~/.config/cctao/config.toml: {why}");
    }
    let savings = if args.json {
        write_check_json(check_json(&report, exit, &next), &counts, out)
    } else {
        let body = format!("{}{}next: {next}\n", report::render_text(&report), failed_tails(&report));
        let line_on = savings_line_on(world.env, config.as_ref().ok().and_then(|config| config.savings_line));
        write_check_text(&body, &counts, line_on, out)
    };
    if savings.engine_runs >= 1 {
        let now = (world.now)();
        let line = savings_log_line(now, &folder, savings.output_tokens, savings.baseline_tokens, session.as_deref());
        append_savings_log(home.as_deref(), &line, world.bound.log_bytes);
        if let Some(session) = &session {
            append_session_keys(home.as_deref(), session, &keys, &world.bound, now);
        }
    }
    if recording {
        let base = base.as_ref().map(|(_, oid)| oid.as_str());
        let run = TelemetryRun { folder: &folder, base, kind: args.kind, paths: &only, exit };
        append_telemetry(&run, &report, home.as_deref(), world);
    }
    exit
}

/// The approval check: without a base nothing is checked and `by` is now's table's; with one, `approvals` asked of
/// the base commit and `rev` as given, its error as it gives it.
fn approval_check(
    rev: Option<&str>,
    path: &Path,
    rf: &RuleFile,
    base: Option<&Oid>,
    world: &CheckWorld,
) -> Result<ApprovalCheck, BaseError> {
    let Some(oid) = base else {
        return Ok(ApprovalCheck { by: rf.approvals.map(|a| a.by), checked: false, unverified: vec![] });
    };
    (world.approvals)(path, rf, oid, rev.unwrap_or_default())
}
