//! `checked_files`: the files a rule's run checked, from its folder's listing, its scope and its engine's file types.

use crate::cargo_audit::CARGO_LOCK;
use crate::clippy::is_rust_source;
use crate::engine_keep::engine_keep;
use crate::mypy::is_python_source;
use crate::ruff::is_ruff_file;
use crate::types::RuleRun;
use crate::vulture::is_vulture_file;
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
/// - else the listed files `rule.applies` to that the engine's file type keeps: an engine given files one by one
///   keeps those its `engine_keep` predicate does, and so do cargo-metadata and swift-package, whose checked files
///   are the manifests in scope (Cargo.toml, Package.swift); clippy, which checks its whole crate, the Rust sources;
///   ruff, pylint and vulture, which walk the folder, each its own default set: ruff `is_ruff_file`, pylint
///   `is_python_source`, vulture `is_vulture_file`; every other engine
///   (SwiftLint, ast-grep, ESLint, Tessera, golangci-lint, git, Periphery, Gitleaks, RuboCop, and ShellCheck, whose
///   scripts are already chosen) every file in scope.
pub(crate) fn checked_files(
    rule: &Rule,
    run: &RuleRun,
    files: Option<&[RelPath]>,
    scripts: Option<&[RelPath]>,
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
    let keep = keep_of(rule.engine);
    let mut checked: Vec<RelPath> =
        listing.iter().filter(|file| rule.applies(file) && keep(Path::new(file.as_str()))).cloned().collect();
    checked.sort();
    checked.dedup();
    Some(checked)
}

/// The file-type predicate of `engine`'s checked files: `engine_keep`'s, else clippy's Rust sources, ruff's, pylint's
/// and vulture's default sets, else every file.
fn keep_of(engine: Engine) -> fn(&Path) -> bool {
    engine_keep(engine).unwrap_or(match engine {
        Engine::Clippy => is_rust_source,
        Engine::Ruff => is_ruff_file,
        Engine::Pylint => is_python_source,
        Engine::Vulture => is_vulture_file,
        _ => |_: &Path| true,
    })
}
