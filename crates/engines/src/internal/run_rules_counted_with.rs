//! `run_rules_counted_with`: every rule of a rule file run by its engine through a host, rules that can share one
//! engine run sharing it, each with its outcome and its count, a too-old check and a check not in cctao's list of
//! its engine's codes naming the engine's version, a rule cctao refuses `Failed` and a rule whose paths match no file of
//! its folder flagged, both without running; ruff rules run under the merge with the project's ruff settings.

use crate::engine_hits::engine_hits;
use crate::files_in_folder::files_in_folder;
use crate::flow_ready::flow_ready;
use crate::host::Host;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use crate::rule_folder::rule_folder;
use crate::rule_reads::rule_reads;
use crate::ruff::{ruff_merge_of, ruff_project_fixed, run_ruff_merged};
use crate::run_rules_listed::run_rules_listed;
use crate::shellcheck::shell_files;
use crate::types::{EngineVersion, RuleRun, Stop};
use rules::{Engine, RelPath, Rule, RuleFile};
use std::path::Path;

pub(crate) fn run_rules_counted_with(
    file: &RuleFile,
    repo: &Path,
    only: &[RelPath],
    host: &Host,
    versions: &[EngineVersion],
) -> Vec<RuleRun> {
    let folder = rule_folder(file, repo).map_err(|err| Stop::Failed {
        code: None,
        stderr: format!("cannot resolve the rule file's folder {}: {err}", repo.join(&file.folder).display()),
    });
    let files = folder.as_deref().ok().and_then(files_in_folder);
    let scripts = folder.as_deref().ok().filter(|_| file.rules.iter().any(|rule| rule.engine == Engine::ShellCheck));
    let scripts: Option<Vec<RelPath>> = scripts.and_then(|folder| shell_files(folder).ok()).map(|paths| {
        paths.iter().map(|path| RelPath::new(&path.to_string_lossy())).collect()
    });
    let top = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let merge = ruff_merge_of(file, folder.as_deref().ok(), &top);
    let floors = versions.to_vec();
    let hits = move |rule: &Rule, folder: Result<&Path, &Stop>, host: &Host| match rule.engine {
        Engine::Ruff => run_ruff_merged(rule, flow_ready(rule, folder, host, &floors, &shell_files)?, host, &merge),
        _ => engine_hits(rule, folder, host, &floors),
    };
    let reads = move |rule: &Rule, folder: &Path, files: &[RelPath], given: &[RelPath]| {
        rule_reads(rule, &ReadsAt {
            folder, top: &top, files, given, read: &regular_text, env: &|name| std::env::var(name).ok(),
        })
    };
    let runs = run_rules_listed(
        file, folder.as_deref(), only, host, versions, files.as_deref(), scripts.as_deref(), &hits, &reads,
    );
    runs.into_iter().map(ruff_project_fixed).collect()
}
