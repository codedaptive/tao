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

pub(crate) fn engine_hits(
    rule: &Rule,
    folder: Result<&Path, &Stop>,
    host: &Host,
    versions: &[EngineVersion],
) -> Result<Vec<Hit>, Stop> {
    engine_hits_with(rule, folder, host, versions, &shell_files)
}
