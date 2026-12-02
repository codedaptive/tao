//! `no_file_listed`: a rule's no-file why from its engine's listing of its folder, the one ladder cctao check and the
//! no-file listing share.

use crate::cargo_audit::{has_lock, lock_listed};
use crate::engine_keep::engine_keep;
use crate::engine_listed::engine_listed;
use crate::source_files::source_files;
use crate::types::Stop;
use rules::{Engine, Rule};
use std::path::{Path, PathBuf};

/// The why of the `Stop::NoFiles` the first step that applies gives `rule` in `folder`, else `None`. The steps, in
/// order: `engine_listed` for ShellCheck with `scripts`; `lock_listed` with `has_lock`, which reads the disk; then,
/// for an engine `engine_keep` gives a file-type predicate (clang-tidy, PMD, mypy, detekt, dart, phpstan,
/// actionlint, sqlfluff, hadolint, yamllint, vale, stylelint, markdownlint, cargo-metadata for Cargo.toml,
/// swift-package for Package.swift), `engine_listed` over `source_files` kept by that predicate, which runs git.
/// Only the step for the rule's own engine lists anything; with no `folder`, or a failed listing, the answer is
/// `None`. It is a `String`, not a `Stop`, because `no_script`, the only source of a step's answer, gives only
/// `NoFiles`.
pub(crate) fn no_file_listed(
    rule: &Rule,
    folder: Option<&Path>,
    scripts: &dyn Fn(&Path) -> Result<Vec<PathBuf>, Stop>,
) -> Option<String> {
    let stop = engine_listed(Engine::ShellCheck, rule, folder, scripts)
        .or_else(|| lock_listed(rule, folder, &has_lock))
        .or_else(|| {
            let keep = engine_keep(rule.engine)?;
            engine_listed(rule.engine, rule, folder, &|folder: &Path| source_files(folder, keep))
        })?;
    match stop {
        Stop::NoFiles { why } => Some(why),
        _ => None,
    }
}
