//! `SKILL_TEXT`: the Claude Code skill `cctao install` writes into each harness it wires, for Code Chi Tao (S-32,
//! S-33).

/// The skill file's whole text: YAML front matter (`name`, `description`), then how to run Tao (`check`, `rules`,
/// `rules --loosened`, `stats`, `import ruff`), then the tokens-saved estimate: the line `cctao check`'s text opens
/// with only when switched on (`CCTAO_TOKENS_SAVED=1` or `savings_line = true`), `--json` carrying the numbers as
/// `saved` always, the log at `~/.local/state/cctao/savings.jsonl` that `cctao stats` sums, and each engine run
/// counting once per plain `CCTAO_SESSION`. It asks the agent for nothing. Last, how to read the exit codes. A Rust
/// constant, compiled in: the repository holds no SKILL.md. The exit codes are the ones
/// crates/cli/src/output/exit_code.rs gives.
pub const SKILL_TEXT: &str = "\
---
name: cctao
description: Check code against the rules this repository has chosen, with Code Chi Tao (cctao check), and read its report.
---

# Code Chi Tao

Tao checks code against the rules a repository or kit has chosen to enforce, and reports what it finds. It
runs engines (clippy, SwiftLint, ruff and ast-grep; cctao does not run Ting yet, so a ting rule always reports not
available) and never edits the code it checks.
The rules come from `tao.toml` at the top of the git repository.

## Commands

- `cctao check [--base <rev> [--added-lines]] [--json] [<path>...]`: check the repository, or only the paths
  given. With `--base`, only what the change since that commit caused is reported; `--added-lines` keeps only the
  findings on lines it added. `--json` prints the report as JSON.
- `cctao rules`: list the rules in force and whether each one's engine is available.
- `cctao rules --loosened --base <rev>`: list what the rule file loosened since that commit; exit 0 nothing, 1
  something loosened, 2 a bad --base or rule file.
- `cctao stats [--since <period>] [--json]`: sum the estimated tokens saved, per repository and in total, from the
  savings log; `<period>` is `<n>d`, `<n>h` or `YYYY-MM-DD`, default `7d`.
- `cctao import ruff [--dry-run | --restore]`: move the project's ruff settings into the rule file, keeping the old
  file as `.old`; `--restore` puts them back, and `cctao uninstall` restores every import first.

## Tokens saved

`cctao check` estimates the tokens it saved against the raw output of the engines it ran (characters / 4, an upper
bound against reading that output whole). The line that shows the estimate is off by default; with
`CCTAO_TOKENS_SAVED=1`, or `savings_line = true` in `~/.config/cctao/config.toml`, the text output opens with:
`[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)`
With `--json` there is no line: the object carries the numbers as `saved`, whether the line is on or off. Each check
that ran an engine appends its numbers to `~/.local/state/cctao/savings.jsonl` unless `cctao state off` turned
recording off, and `cctao stats` sums the estimates.
With `CCTAO_SESSION` set to a plain file name (not empty; no `/`, `\\`, `:`, NUL or `..`), each engine run counts once
per session; without one, every run counts.

## Exit codes

- 0: nothing refuses; warnings alone exit 0.
- 1: a quality error finding refuses the change. Fix it, or add an approved exception, with its expires date, to
  the rule file.
- 2: a usage error. The message says what to type instead.
- 3: a rule could not run because its engine, or what the rule needs, is not available. Do what the message names
  (install the engine; for clippy, put the rule file inside the Cargo project it checks), or run without those rules;
  cctao does not run Ting yet.
- 4: security error findings only. Raise them with their owner; work goes on.
- 5: an engine failed. Read its output.
- 6: a rule of the repository's own covers nothing: its paths match no file, or no file its engine checks.

\"Not available\" is never \"clean\": exit 3 means some rules did not run, so the code was not fully checked.
";
