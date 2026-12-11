//! `engine_hits`: one rule's hits from its engine's entry, ShellCheck's scripts, clang-tidy's sources, PMD's Java
//! files, mypy's Python files, detekt's Kotlin sources, dart's .dart files, PHPStan's PHP files, actionlint's
//! workflows, sqlfluff's SQL files, hadolint's Dockerfiles, yamllint's YAML files, Vale's files, stylelint's CSS
//! files and markdownlint's Markdown files listed from the repository.

use crate::engine_hits_with::engine_hits_with;
use crate::host::Host;
use crate::shellcheck::shell_files;
use crate::types::{EngineVersion, Hit, Stop};
use rules::Rule;
use std::path::Path;

/// `engine_hits_with` listing ShellCheck's scripts with `shell_files` (git): a ShellCheck rule's scripts, a cargo-audit
/// rule's Cargo.lock, a clang-tidy rule's C-family sources (`source_files` with `is_c_source`, git), a PMD rule's Java
/// files (`java_files`, git), a mypy rule's Python files (`python_files`, git), a detekt rule's Kotlin sources
/// (`kotlin_files`, git), a dart rule's .dart files (`source_files` with `is_dart_source`, git), a phpstan rule's PHP files (`source_files`
/// with `is_php_source`, git), an actionlint rule's workflows (`source_files` with `is_workflow`, git), a sqlfluff
/// rule's SQL files (`source_files` with `is_sql_source`, git), a hadolint rule's Dockerfiles (`source_files` with
/// `is_dockerfile`, git), a yamllint rule's YAML files (`source_files` with `is_yaml_source`, git), a vale rule's
/// files (`source_files` with `is_vale_source`, git), a stylelint rule's CSS files (`source_files` with
/// `is_css_source`, git) and a markdownlint rule's Markdown files (`source_files` with `is_markdown_source`, git) are
/// looked for before availability, so an absent engine with no file in the rule's paths is `NoFiles`, not
/// `NotAvailable`. Then a rule with `only_with_base` and no base is
/// `NotAvailable` with `rules::ONLY_WITH_BASE_WHY` before any lookup. Then an engine that `unavailable` stops is
/// `NotOnPath` for a program it needs that is not on PATH, or `NotAvailable` when it is never available (Tessera); with
/// the folder resolved, an engine whose version in `versions` is in no tested line and not above the newest, or was not
/// read, is `NotAvailable` with `tested_why`'s why; an engine whose version is older than the release its list of
/// codes was taken from is `NotAvailable` with `list_floor`'s why; in each case its flow never runs. An available
/// engine with an unresolved folder gets that folder's `Stop`; otherwise its entry's flow runs the rule through `host`.
pub(crate) fn engine_hits(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    versions: &[EngineVersion],
) -> Result<Vec<Hit>, Stop> {
    engine_hits_with(rule, folder, host, versions, &shell_files)
}
