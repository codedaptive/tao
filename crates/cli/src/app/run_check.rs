use super::append_telemetry::append_telemetry;
use super::approval_check_of::approval_check_of;
use super::check_report::check_report;
use super::discover_rule_file::discover_rule_file;
use super::not_read_line::not_read_line;
use super::only_paths::only_paths;
use super::read_overrides::read_overrides;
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
use crate::home_files::{
    append_savings_log, append_session_keys, config_path, pick_session, read_user_config, savings_line_on, TelemetryRun,
};
use crate::{check_json, exit_code, failed_tails, next_step, savings_log_line, CheckArgs, UsageError};
use engines::NotAvailableCause;
use rules::Engine;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

const BASE_FAILED_FIX: &str = "see the engine output above; --added-lines checks the change without running the base";

pub fn run_check(args: &CheckArgs, cwd: &Path, world: &CheckWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    super::report_to::report_to(out, err, |out, err| check_body(args, cwd, world, out, err))
}

fn check_body(args: &CheckArgs, cwd: &Path, world: &CheckWorld, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let top = (world.toplevel)(cwd);
    let repo = top.clone().unwrap_or_else(|_| cwd.to_path_buf());
    let path = match discover_rule_file(args.rules.as_deref(), cwd, &|| top.clone(), world.exists) {
        Ok(path) => path,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let mut rf = match (world.read)(&path) {
        Ok(rf) => rf,
        Err(problems) => return write_problems(&path, &problems, args.json, out),
    };
    let project = (world.ruff_project_rule)(&rf, &repo).map(|rule| rf.rules.extend(rule));
    let rf = select_rules(&rf, args.kind);
    let only = match only_paths(&args.paths, cwd, &rf.folder) {
        Ok(only) => only,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let base = match resolve_base(args.base.as_deref(), &path, world) {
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
    let counted = match project {
        Err(why) => Err(why),
        Ok(()) if has_ruff => (world.silenced_by_settings)(&rf, &path, &repo, &only, &checked),
        Ok(()) => Ok(vec![]),
    };
    let not_read = has_ruff.then(|| not_read_line(&(world.ruff_not_read)(&rf, &repo, &checked))).flatten();
    let (runs, entries) = match counted {
        Ok(entries) => (checked.runs, settings_silencers(entries)),
        Err(why) => (ruff_runs_failed(checked.runs, &why), vec![]),
    };
    let base_at = base.as_ref().map(|(top, oid)| (top.as_path(), oid));
    let (mut report, base_failed) =
        match check_report(world, &rf, (&repo, &only), base_at, args.added_lines, runs, &check, err) {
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
    if let Some(line) = not_read {
        let _ = writeln!(err, "{line}");
    }
    if let Err(why) = &config {
        let _ = writeln!(err, "cctao: ignoring ~/.config/cctao/config.toml: {why}");
    }
    let repos = top.map_or_else(|_| vec![cwd.to_path_buf(), folder.clone()], |top| vec![top]);
    let overrides = read_overrides(world.files, home.as_deref(), &config, &repos, err);
    let entry = |setting, file: &Path| report::OverrideInForce { setting, file: file.display().to_string() };
    let mut entries: Vec<_> = rf.refusal_overrides().into_iter().map(|setting| entry(setting, &path)).collect();
    if let (Ok(overrides), Some(home)) = (&overrides, home.as_deref()) {
        let file = config_path(home);
        entries.extend(overrides.in_force().into_iter().map(|setting| entry(setting.to_string(), &file)));
    }
    report = report.with_overrides(entries);
    let overrides = overrides.unwrap_or_default();
    let exit = exit_code(&report);
    let pairs: Vec<_> = report.not_available.iter().map(|na| (na, causes.get(&na.rule).copied())).collect();
    let next = next_step(
        exit,
        base_failed.then_some(BASE_FAILED_FIX),
        &path,
        &pairs,
        args.json,
        !report.uncertain.is_empty(),
    );
    let savings = if args.json {
        write_check_json(check_json(&report, exit, &next), &counts, out)
    } else {
        let body = format!("{}{}next: {next}\n", report::render_text(&report), failed_tails(&report));
        let line_on = savings_line_on(world.env, config.as_ref().ok().and_then(|config| config.savings_line));
        write_check_text(&body, &counts, line_on, out)
    };
    let Ok(savings) = savings else { return 2 };
    if out.flush().is_err() {
        return 2;
    }
    if savings.engine_runs >= 1 {
        let now = (world.now)();
        let line = savings_log_line(now, &folder, savings.output_tokens, savings.baseline_tokens, session.as_deref());
        append_savings_log(world.files, home.as_deref(), &line, world.bound.log_bytes, &overrides);
        if let Some(session) = &session {
            append_session_keys(world.files, home.as_deref(), session, &keys, &world.bound, now, &overrides);
        }
    }
    if recording {
        let base = base.as_ref().map(|(_, oid)| oid.as_str());
        let run = TelemetryRun { folder: &folder, base, kind: args.kind, paths: &only, exit };
        append_telemetry(&run, &report, home.as_deref(), world, &overrides);
    }
    exit
}

