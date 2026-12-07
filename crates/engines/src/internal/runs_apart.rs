//! `runs_apart`: whether a rule's check cannot be narrowed under an engine that can.

use rules::{Engine, Rule};

/// pylint's checks that compare modules with each other: duplicate code and import cycles, by code and by name.
/// Given only some files, pylint would miss a duplicate or a cycle that runs through a file left out.
const APART_PYLINT: [&str; 4] = ["R0801", "duplicate-code", "R0401", "cyclic-import"];

/// True when `rule`'s check cannot be narrowed although its engine can: a pylint rule whose check is in
/// `APART_PYLINT`. Such a rule runs apart, alone and over the folder, its findings still cut to the paths given.
pub(crate) fn runs_apart(rule: &Rule) -> bool {
    rule.engine == Engine::Pylint && APART_PYLINT.contains(&rule.check.as_str())
}
