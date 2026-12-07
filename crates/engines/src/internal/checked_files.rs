//! `checked_files`: the files a rule's run checked, from its folder's listing, its scope and its engine's file types.

use crate::cargo_audit::CARGO_LOCK;
use crate::kept_by::kept_by;
use crate::package_cut::package_cut;
use crate::types::RuleRun;
use rules::{Engine, RelPath, Rule, RuleOutcome};
use std::path::Path;

/// The files `run`, `rule`'s run, checked, relative to the rule file's folder, sorted, no duplicates: what
/// `RuleRun::files` holds. cli hashes each of them for the run's per-session key, so a run counts once per session
/// until a file it checked changes. In order:
/// - `Some(empty)` when the run ran nothing: `run.no_files` set, or its outcome `NotAvailable`, whatever the listing;
/// - the listing is `scripts` (the folder's shell scripts, chosen by shebang) for a ShellCheck rule; `CARGO_LOCK`
///   alone for a cargo-audit rule, whatever `files` holds, since cargo-audit reads the folder's lock file from disk
///   and a run past its no-file step (`lock_listed`) found it there, git-ignored or not; else `files` (the folder's
///   tracked and untracked-not-ignored files). No listing gives `None`, not known;
/// - the listed files `rule.applies` to that the engine's file type keeps: an engine given files one by one
///   keeps those its `engine_keep` predicate does, and so do cargo-metadata and swift-package, whose checked files
///   are the manifests in scope (Cargo.toml, Package.swift); clippy, which checks its whole crate, the Rust sources
///   (the listing's, so those of non-default workspace members too, which the run does not lint); ruff, pylint and
///   vulture, which walk the folder, each its own default set: ruff `is_ruff_file`, pylint `is_python_source`,
///   vulture `is_vulture_file` (`kept_by` gives each); every other engine
///   (SwiftLint, ast-grep, ESLint, Tessera, golangci-lint, git, Periphery, Gitleaks, RuboCop, and ShellCheck, whose
///   scripts are already chosen) every file in scope;
/// - then, with a non-empty `only` (the paths a narrowed run was given, relative to the folder), those files cut by
///   `package_cut`: the files under the paths, and for clippy and golangci-lint every file of a package holding one,
///   since they check whole packages, and for ruff every file under the folders it was given (`ruff_folders`). A
///   run over the folder (its engine cannot narrow, its check runs apart, a gitleaks path holds its own settings, or
///   no `only`) is given `only` empty and keeps its whole set.
pub(crate) fn checked_files(
    rule: &Rule,
    run: &RuleRun,
    files: Option<&[RelPath]>,
    scripts: Option<&[RelPath]>,
    only: &[RelPath],
) -> Option<Vec<RelPath>> {
    if run.no_files.is_some() || matches!(run.outcome, RuleOutcome::NotAvailable { .. }) {
        return Some(Vec::new());
    }
    let lock = [RelPath::new(CARGO_LOCK)];
    let listing: &[RelPath] = match rule.engine {
        Engine::ShellCheck => scripts?,
        Engine::CargoAudit => &lock,
        _ => files?,
    };
    let keep = kept_by(rule.engine);
    let kept: Vec<RelPath> =
        listing.iter().filter(|file| rule.applies(file) && keep(Path::new(file.as_str()))).cloned().collect();
    let mut checked = package_cut(rule.engine, listing, kept, only);
    checked.sort();
    checked.dedup();
    Some(checked)
}
