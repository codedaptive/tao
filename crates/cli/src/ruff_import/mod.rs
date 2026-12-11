//! The pure part of `cctao import ruff` (SPEC-engine-settings, 2 and 3): the project's ruff settings into rule-file
//! text (`settings`), and pyproject.toml's `[tool.ruff]` tables cut out and put back byte for byte (`pyproject`).
//! Both find a TOML text's table header lines with `header_path`.

mod header_path;
pub(crate) mod pyproject;
pub(crate) mod settings;

#[cfg(test)]
mod header_path_tests;
