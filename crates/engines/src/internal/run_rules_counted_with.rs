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

/// Each rule's run, as `run_rules_versioned_at` gives its runs, in rule-file order, with the programs run and looked up
/// through `host`. The folder is resolved once and, when it resolves, its tracked and untracked-not-ignored regular
/// files are listed once (`files_in_folder`, None outside a git repository); `run_rules_listed` then fails each rule
/// cctao refuses and flags each rule whose paths match none of them, with nothing run for either, and runs the rest,
/// sharing a run where rules can (`shared_groups`, `run_group`). A check the engine said it does not know, or one not
/// in cctao's list of its engine's codes, names the engine's version from `versions` (`stopped`). A rule whose
/// engine's version in `versions` is in no tested line and not above the newest, or was not read (`tested_why`), or
/// is older than the release its list of codes was taken from (`list_floor`), is not available (inside
/// `engine_hits` or, for ruff, `flow_ready`, after the no-file, base and PATH steps). When the folder resolves and some rule is a
/// ShellCheck rule, its shell scripts are listed once too (`shell_files`, None when git cannot list them); each run
/// then carries the files it checked from these listings (`checked_files`, through `run_rules_listed`).
/// When the folder cannot be resolved, nothing is listed, a rule cctao refuses is still `Failed` with its refusal, a rule
/// with `only_with_base` and no base is still `NotAvailable` with `rules::ONLY_WITH_BASE_WHY`, a rule whose engine
/// is not available, or older than its list, is still `NotAvailable`, and every other rule is `Failed` with no exit
/// code and nothing runs. The tested check needs a resolved folder, and `run_rules_versioned_with` gives no version
/// for an unresolved one, so in production neither it nor the floor fires there.
///
/// Ruff rules run under the merge with the project's ruff settings (SPEC-engine-settings 1): `ruff_merge_of` reads it
/// once, from the rule file's folder up to the repository's top (`repo` canonicalized, else as given), and each ruff
/// rule is settled by `flow_ready` (the same steps `engine_hits` takes) and then run by `run_ruff_merged`. Every run
/// then goes through `ruff_project_fixed`, which moves each `ruff-project` finding's code into its fix.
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
        // A script's path that is not UTF-8 is read lossily: `RelPath` holds a `String`.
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
