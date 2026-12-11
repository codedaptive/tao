//! `RUFF`: the ruff engine as an entry.

use super::{parse_ruff, ruff_refusal, unknown_selector};
use crate::entry::{run_plain, version_word, Entry, Narrow, Params, Pick, Reach, Threshold, VersionProbe};
use rules::Engine;

/// `ruff check --no-cache --output-format json --select=<check> [--config=<config>] .` run in the rule file's folder,
/// read by `parse_ruff`. `--no-cache` leaves no `.ruff_cache/` in the checked folder (settled S-21). The check and the
/// config are joined to their options with `=`, so a value beginning with `-` is read as the value, never as an option
/// (S-35). A check cctao cannot match back to its findings is refused before running (`ruff_refusal`), and ruff saying
/// it does not know a selector (`unknown_selector`) makes the rule not available.
///
/// This is the command of `RUFF.run` (`run_plain`), which takes no part in the project's ruff settings. A check run
/// in production goes through `run_ruff_merged`, whose command (`merged_cmd`) has its own arguments and settings.
///
/// Ruff reads one param, `max_complexity`: a whole number from 1 to 1000, read only with check `C901`
/// (`threshold_of`). It reaches ruff as one inline argument `--config=lint.mccabe.max-complexity=<n>`, passed after
/// the rule's `--config=<config>`; ruff layers an inline `--config` over that file and over the folder's own
/// discovered config, so the threshold wins over the same key set there, and nothing is written. A threshold out of
/// range or on another check, and any other param but `ignore` and `per_file_ignores` (which give no argument here:
/// the rules crate checks them and the merged run passes them as settings), make the rule `Failed` before running
/// (`threshold_run`, `param_args`).
///
/// Narrowed (`Narrow::Paths`): with paths given, the trailing `.` is replaced by `--force-exclude` and the folders
/// holding the paths (`ruff_folders`, each as `./<path>`, `.` as it is), so ruff walks those folders and applies its
/// config's `include` and excludes as the whole run does; a file named to it would skip `include`.
pub static RUFF: Entry = Entry {
    name: "ruff",
    engine: Engine::Ruff,
    program: "ruff",
    needs: &["ruff"],
    never: None,
    args: &["check", "--no-cache", "--output-format", "json"],
    pick: Pick::Arg("--select="),
    params: Params::Thresholds {
        args: &[],
        thresholds: &[Threshold {
            name: "max_complexity",
            check: "C901",
            max: 1000,
            setting: |n| format!("lint.mccabe.max-complexity={n}"),
        }],
        reach: Reach::Arg("--config="),
    },
    config: Some("--config="),
    after: &["."],
    narrow: Narrow::Paths { whole: &["."], flags: &["--force-exclude"] },
    version: Some(VersionProbe { args: &["--version"], read: version_word, wrap: None }),
    lines: &["0.17"],
    refuse: ruff_refusal,
    unknown: unknown_selector,
    read: parse_ruff,
    run: run_plain,
};
