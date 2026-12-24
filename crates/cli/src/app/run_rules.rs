use super::discover_rule_file::discover_rule_file;
use super::rules_not_applicable::rules_not_applicable;
use super::run_loosened::run_loosened;
use super::write_failure::write_failure;
use super::write_newer_warnings::write_newer_warnings;
use super::write_problems::write_problems;
use super::RulesWorld;
use crate::{next_step, rules_json, rules_text, RulesArgs};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

pub fn run_rules(
    args: &RulesArgs,
    cwd: &Path,
    world: &RulesWorld,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    super::report_to::report_to(out, err, |out, err| rules_body(args, cwd, world, out, err))
}

fn rules_body(
    args: &RulesArgs,
    cwd: &Path,
    world: &RulesWorld,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    if let Some(rev) = args.base.as_deref() {
        return run_loosened(args, rev, cwd, world, out, err);
    }
    let top = (world.toplevel)(cwd);
    let repo = top.clone().unwrap_or_else(|_| cwd.to_path_buf());
    let path = match discover_rule_file(args.rules.as_deref(), cwd, &|| top.clone(), world.exists) {
        Ok(path) => path,
        Err(e) => return write_failure(&e, args.json, out, err),
    };
    let day = report::utc_date((world.now)());
    let mut rf = match (world.read)(&path) {
        Ok(rf) => rf,
        Err(problems) => return write_problems(&path, &problems, args.json, out),
    };
    let project = (world.ruff_project_rule)(&rf, &repo).map(|rule| rf.rules.extend(rule));
    let not_applicable = rules_not_applicable(&rf, &(world.no_file_rules)(&rf, &repo));
    let folder = cwd.join(&rf.folder);
    let availability = |rule: &rules::Rule| (world.availability)(rule, &folder);
    let exit = if args.json {
        write_json(out, rules_json(&path, &rf, &availability, day, &not_applicable), 0, None, &path)
    } else {
        write_text(out, &rules_text(&path, &rf, &availability, day, &not_applicable), 0, None, &path)
    };
    let mut engines = Vec::new();
    for rule in &rf.rules {
        if !engines.contains(&rule.engine) {
            engines.push(rule.engine);
        }
    }
    let versions: Vec<_> = engines
        .into_iter()
        .filter(|&engine| (world.installed)(engine, &folder) == engines::Availability::Available)
        .map(|engine| report::EngineVersion::new(engine, (world.version)(engine, &folder)))
        .collect();
    write_newer_warnings(&versions, err);
    if let Err(why) = project {
        let _ = writeln!(err, "cctao: warning: ruff project settings not read: {why}");
    }
    exit
}

/// `text`, then the `next:` line for `exit` and the rule file at `rule_file`; returns `exit`.
fn write_text(out: &mut dyn Write, text: &str, exit: u8, fix: Option<&str>, rule_file: &Path) -> u8 {
    let _ = writeln!(out, "{text}next: {}", next_step(exit, fix, rule_file, &[], false));
    exit
}

/// The object with `exit` and `next` (for the rule file at `rule_file`) added, on one line; returns `exit`.
fn write_json(out: &mut dyn Write, mut value: Value, exit: u8, fix: Option<&str>, rule_file: &Path) -> u8 {
    if let Some(object) = value.as_object_mut() {
        object.insert("exit".to_string(), json!(exit));
        object.insert("next".to_string(), json!(next_step(exit, fix, rule_file, &[], true)));
    }
    let _ = writeln!(out, "{value}");
    exit
}
