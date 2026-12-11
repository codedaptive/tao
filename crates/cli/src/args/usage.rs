//! `USAGE`: the text `cctao help` prints for Code Chi Tao.

/// Tao's usage: one line per command form, then where the rule file comes from. Then the savings paragraph: each
/// check that ran an engine for a rule other than a watch rule estimates the tokens saved (characters / 4, an upper
/// bound against reading the raw output whole); the line that prints it is off by default, `CCTAO_TOKENS_SAVED=1` or
/// `savings_line = true` in ~/.config/cctao/config.toml turns it on (`CCTAO_TOKENS_SAVED=0` keeps it off, the variable
/// winning over the file); the JSON `saved` object is always there; each such check appends to
/// ~/.local/state/cctao/savings.jsonl unless recording is off, and `cctao stats` sums it; with a plain CCTAO_SESSION
/// each engine run counts once per session (its keys in ~/.local/state/cctao/sessions/), without one every run counts.
/// Then the state paragraph: what `cctao state` shows, where the state folder and the config are, what
/// `cctao state off` and `on` write, that a config or a folder on its way that is not a plain file or folder is
/// refused, and the bound on what is kept. Then the import paragraph: which ruff settings `cctao import ruff` moves
/// into the rule file and where each part goes, what it leaves behind as `.old`, its record in
/// ~/.local/state/cctao/imports.jsonl, what `--dry-run` and `--restore` do, and that `cctao uninstall` restores every
/// import first. Last, cctao check's exit codes, one line each, worded from OUTPUT.md's
/// "Exit codes" table plus 6 (SPEC-baseline "Which rules apply"), and the order in which the first that applies wins;
/// then one line for the exit codes of `cctao rules --loosened`.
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
cctao stats [--since <period>] [--json]
cctao import ruff [--rules <path>] [--dry-run | --restore]
cctao help
cctao --version

The rule file is --rules <path>, else tao.toml at the top of the git repository.

Each cctao check that ran an engine for a rule other than a watch rule estimates the tokens it saved against the
raw output of those engines (characters / 4): an upper bound, the saving against reading that output whole.
The line that prints it is off by default: CCTAO_TOKENS_SAVED=1, or savings_line = true in ~/.config/cctao/config.toml,
opens check's text output with it, and CCTAO_TOKENS_SAVED=0 keeps it off whatever the file says:
[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)
The JSON saved object is always there. Each such check, text or JSON, appends a line to
~/.local/state/cctao/savings.jsonl unless recording is off; cctao stats sums it (--since <n>d, <n>h or YYYY-MM-DD;
default 7d). With CCTAO_SESSION set to a plain file name (not empty; no /, \\, :, NUL or ..), each engine run counts
once per session, its keys in ~/.local/state/cctao/sessions/<CCTAO_SESSION>.keys; without one every run counts.

cctao state shows where cctao keeps its files and what they hold: the state folder ~/.local/state/cctao (the
savings log, the local findings log (one file per repository in telemetry/, on by default; cctao state off turns it
off), each session's keys in sessions/, the install record, the import record) and the config
~/.config/cctao/config.toml. cctao state off writes state = false in the config, and cctao check then writes nothing
in the state folder; cctao state on writes state = true.
A config.toml, or a folder on its way, that is not a plain file or folder is refused: exit 2, nothing written.
Each log holds at most 16 MiB, one older file kept; keys files unchanged for 30 days are removed.

cctao import ruff moves the project's ruff settings (the first .ruff.toml, ruff.toml or pyproject.toml [tool.ruff]
from the rule file's folder up to the top of the repository) into the rule file: one rule per selector, the
silencers as each rule's ignore and per_file_ignores params, other settings into tao-ruff.toml beside the rule file.
ruff.toml or .ruff.toml is renamed to <name>.old; pyproject.toml's [tool.ruff] tables are cut into
pyproject.toml.ruff.old. Each import is recorded in ~/.local/state/cctao/imports.jsonl. --dry-run prints what it
would do and changes nothing; --restore puts the settings back; cctao uninstall restores every import first.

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
