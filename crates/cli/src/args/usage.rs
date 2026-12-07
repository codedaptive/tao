//! `USAGE`: the text `cctao help` prints for Code Chi Tao.

/// Tao's usage: one line per command form, then where the rule file comes from. Then the savings paragraph: the
/// tokens-saved estimate that opens check's text output, with a CODETEAM_SESSION that is a plain file name, when an
/// engine ran for a rule other than a watch rule (characters / 4, an upper bound), each engine run counted once per
/// session (its keys in ~/.local/state/cctao/sessions/<CODETEAM_SESSION>.keys), the `savings_line` switch in
/// ~/.config/cctao/config.toml, and the log at ~/.local/state/cctao/savings.jsonl, written under the same conditions
/// by a check that prints its report, unless recording is off. Then the state paragraph: what `cctao state` shows,
/// where the state folder and the config are, what `cctao state off` and `on` write, that a config or a folder on its
/// way that is not a plain file or folder is refused, and the bound on what is kept.
/// Last, cctao check's exit codes, one line each, worded from OUTPUT.md's "Exit codes" table plus 6 (SPEC-baseline
/// "Which rules apply"), and the order in which the first that applies wins; then one line for the exit codes of `cctao rules --loosened`.
pub const USAGE: &str = "\
usage:
cctao check [--rules <path>] [--base <rev> [--added-lines]] [--kind quality|security] [--json] [<path>...]
cctao rules [--rules <path>] [--json]
cctao rules --loosened --base <rev> [--rules <path>] [--json]
cctao baseline test [--set <name@version>] [--json]
cctao install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y]
cctao uninstall
cctao state [--json]
cctao state off|on
cctao help
cctao --version

The rule file is --rules <path>, else tao.toml at the top of the git repository.

With CODETEAM_SESSION set to a plain file name (not empty; no /, \\, :, NUL or ..), when an engine ran for a rule
other than a watch rule, cctao check's text output opens with an estimate of the tokens saved against the raw output
of the engines it ran (characters / 4). It is an upper bound: the saving against reading that output whole.
Each engine run counts once per session: the same rule and engine on the same file contents again counts 0, and a
check whose runs all count 0 has no line. The session's keys are kept in
~/.local/state/cctao/sessions/<CODETEAM_SESSION>.keys.
savings_line = false in ~/.config/cctao/config.toml turns the line and its ask off; the JSON saved object stays.
Each such check that prints its report, text or JSON, appends a line to ~/.local/state/cctao/savings.jsonl unless recording is off.

cctao state shows where cctao keeps its files and what they hold: the state folder ~/.local/state/cctao (the
savings log, one telemetry file per repository in telemetry/, each session's keys in sessions/, the install record)
and the config ~/.config/cctao/config.toml. cctao state off writes state = false in the config, and cctao check then
writes nothing in the state folder; cctao state on writes state = true.
A config.toml, or a folder on its way, that is not a plain file or folder is refused: exit 2, nothing written.
Each log holds at most 16 MiB, one older file kept; keys files unchanged for 30 days are removed.

cctao check exits with:
0  nothing refuses; warnings alone end here
1  a kept quality error finding
2  nothing was checked: a usage error, no rule file or a problem in it, or a bad path or --base
3  a rule was not available
4  kept error findings, all of them security ones
5  a rule failed: its engine gave no answer that can be read, or the rule was refused
6  a rule of the repository's own covers nothing
The first that applies wins, in this order: 2, 1, 5, 3, 4, 6, 0.
cctao rules --loosened exits 0 when nothing loosened, 1 when something did, 2 for a bad --base or rule file.
";
