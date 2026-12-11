//! `run_check`: `cctao check`, from finding the rule file to the report and its exit code.

use super::append_telemetry::append_telemetry;
use super::approval_check_of::approval_check_of;
use super::check_report::check_report;
use super::discover_rule_file::discover_rule_file;
use super::not_read_line::not_read_line;
use super::only_paths::only_paths;
use super::report_engines::report_engines;
use super::resolve_base::resolve_base;
use super::ruff_runs_failed::ruff_runs_failed;
use super::select_rules::select_rules;
use super::session_counts::session_counts;
use super::settings_silencers::settings_silencers;
use super::write_check_json::write_check_json;
use super::write_check_text::write_check_text;
use super::write_failure::write_failure;
use super::write_newer_warnings::write_newer_warnings;
use super::write_problems::write_problems;
use super::{BaseError, CheckWorld};
use crate::home_files::{append_session_keys, pick_session, read_user_config, savings_line_on, TelemetryRun};
use crate::{append_savings_log, check_json, exit_code, failed_tails, next_step, savings_log_line, CheckArgs, UsageError};
use engines::NotAvailableCause;
use rules::Engine;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

/// exit 5's next step when a rule failed on the base: `--added-lines` checks the change without the base run.
const BASE_FAILED_FIX: &str = "see the engine output above; --added-lines checks the change without running the base";

/// Asks git for the repository's top holding `cwd` (`cwd` itself when git gives none, so a `--rules` check outside
/// git still runs); the project rule, the runs, the counts, the base run and the not-read line all get that top as
/// their repository, so the folder cctao starts in plays no part (command-line paths stay relative to `cwd`).
/// Then finds and reads the rule file, adds `ruff-project` when the project's ruff settings select codes (before `--kind`
/// cuts the rules), turns the paths into paths under the rule file's folder and resolves `--base` before any engine
/// runs; then runs the rules, given the base commit when `--base` is given, and prints the report (`check_report`):
/// with `--base` alone by the comparison, the rules with findings run again on the base commit; with `--added-lines`
/// too by the added lines. A rule that failed or was not available on the base is a failed rule (exit 5), and `next:`
/// adds that `--added-lines` checks the change without running the base. With a ruff rule selected, what the ruff
/// settings silenced is counted (`silenced_by_settings`, at the same top as the runs) and handed to the report
/// whole (`with_settings_silenced`); when the count cannot be made, every ruff rule whose run completed is a failed
/// rule carrying the why (`ruff_runs_failed`). The report carries the engines found, each with its version and
/// whether engines tested it; each engine newer than tested gets one warning line on `err`, then the ruff settings
/// files no run reads get one (`not_read_line`); neither changes stdout or the exit code. The approval check, with
/// `--base`, judges each exception the change brings (a git error or an unreadable base rule file is exit 2; the base
/// rule file's problems are listed labelled `<path> (at <rev>)`, exit 2). Text is report's text, each failed rule's
/// stderr tail and a `next:` line; JSON is one object carrying `exit`, `next` and `saved`. Returns the exit code.
///
/// The user's config is read once; `state` off means no session, nothing counted (`saved` all 0) and no savings log
/// line, session keys or telemetry line. A config it cannot use prints `cctao: ignoring
/// ~/.config/cctao/config.toml: <why>` on `err` once a report is printed, and the defaults are used. With recording
/// on, runs count once per session (`session_counts`); the text opens with the tokens-saved line when one was counted
/// and the line is on; a counted run writes the savings log line and, with a session, its keys, within `world.bound`
/// at `world.now`; with a HEAD commit, one telemetry line (`append_telemetry`). A rule file not found, a path outside
/// its folder, a base that does not resolve or a report that cannot be built is a usage error on `err` (under
/// `--json` also an `{"error", "exit", "next"}` object on `out`); a rule file with problems lists them on `out`. Both
/// exit 2 and write nothing under the home folder. Write errors are ignored.
pub fn run_check(args: &CheckArgs, cwd: &Path, world: &CheckWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let top = (world.toplevel)(cwd);
    let repo = top.clone().unwrap_or_else(|_| cwd.to_path_buf());
    let path = match discover_rule_file(args.rules.as_deref(), cwd, &|| top.clone(), world.exists) {
        Ok(path) => path,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let rf = match (world.read)(&path) {
        Ok(mut rf) => {
            rf.rules.extend((world.ruff_project_rule)(&rf, &repo));
            select_rules(&rf, args.kind)
        }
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
    let check = match approval_check_of(args.base.as_deref(), &path, &rf, base.as_ref().map(|(_, oid)| oid), world) {
        Ok(check) => check,
        Err(BaseError::Usage(e)) => return write_failure(&e, args.json, out, err),
        Err(BaseError::Problems(label, problems)) => return write_problems(&label, &problems, args.json, out),
    };
    let checked = (world.run_rules)(&rf, &repo, &only, base.as_ref().map(|(_, oid)| oid.as_str()));
    let folder = cwd.join(&rf.folder);
    let home = (world.home)();
    let config = read_user_config(home.as_deref());
    let recording = config.as_ref().map_or(true, |config| config.state);
    let session = pick_session(world.env).filter(|_| recording);
    let (counts, keys) = session_counts(&checked.runs, &rf, &folder, home.as_deref(), session.as_deref(), recording);
    let causes: HashMap<String, NotAvailableCause> =
        checked.runs.iter().filter_map(|r| Some((r.rule.clone(), r.not_available_cause?))).collect();
    let has_ruff = rf.rules.iter().any(|rule| rule.engine == Engine::Ruff);
    let counted = if has_ruff { (world.silenced_by_settings)(&rf, &path, &repo, &only, &checked) } else { Ok(vec![]) };
    let (runs, entries) = match counted {
        Ok(entries) => (checked.runs, settings_silencers(entries)),
        Err(why) => (ruff_runs_failed(checked.runs, &why), vec![]),
    };
    let base_at = base.as_ref().map(|(top, oid)| (top.as_path(), oid));
    let (mut report, base_failed) =
        match check_report(world, &rf, (&repo, &only), base_at, args.added_lines, runs, &check) {
            Ok(built) => built,
            Err(r) => {
                let e = UsageError {
                    what: format!("cannot build the report: {r}"),
                    fix: "Check that the rule file's folder is inside the repository and git runs here.".to_string(),
                };
                return write_failure(&e, args.json, out, err);
            }
        };
    report = report.with_settings_silenced(&rf, entries);
    report.engines = report_engines(checked.engines, &|engine| (world.availability)(engine, &folder));
    write_newer_warnings(&report.engines, err);
    if let Some(line) = has_ruff.then(|| not_read_line(&(world.ruff_not_read)(&rf, &repo))).flatten() {
        let _ = writeln!(err, "{line}");
    }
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

