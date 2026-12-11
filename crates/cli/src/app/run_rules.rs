//! `run_rules`: `cctao rules`, from finding the rule file to the listing and its exit code, or with `--loosened` what
//! the rule file loosened since `--base`.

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

/// With `--base`, runs `run_loosened` instead: what the rule file loosened since that base, exit 0, 1 or 2
/// (`parse_rules_args` gives `--base` only together with `--loosened`).
/// Otherwise asks git once for the repository's top holding `cwd` (`cwd` itself when git gives none), finds the rule
/// file, reads it, adds the rule `ruff-project` when `world.ruff_project_rule` gives one for that top (so the listing,
/// the not-applicable judgment and the version warnings all see it), and prints its rules with each engine's
/// availability for the rule file's folder, the rules not applicable here with the whys `cctao check` gives them
/// from the same top (`world.no_file_rules`; no engine runs), and its exceptions in force and expired on the UTC
/// day holding `world.now` (exit 0, whatever the availability or the dates: listing is not checking) or its problems
/// (exit 2), as text ending in a `next:` line or as one JSON object carrying `exit` and `next`. After the listing,
/// each distinct engine of the rules is asked its version once (`world.version`, for the same folder) and one line
/// goes on `err` per engine newer than every line engines tested; the listing and the exit code are the same either
/// way. A rule file that cannot be found is a usage error on `err` (and, under `--json`, an `{"error", "exit",
/// "next"}` object on `out`), exit 2. Write errors are ignored: a closed pipe is not cctao's failure.
pub fn run_rules(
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
    // `repo` is the top `cctao check` hands the engines, so both judge the same folder.
    if let Some(rule) = (world.ruff_project_rule)(&rf, &repo) {
        rf.rules.push(rule);
    }
    let not_applicable = rules_not_applicable(&rf, &(world.no_file_rules)(&rf, &repo));
    let folder = cwd.join(&rf.folder);
    let availability = |engine| (world.availability)(engine, &folder);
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
        .map(|engine| report::EngineVersion::new(engine, (world.version)(engine, &folder)))
        .collect();
    write_newer_warnings(&versions, err);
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
