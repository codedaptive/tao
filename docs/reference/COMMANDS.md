# Commands and flags

Every command `cctao` takes and every flag of `cctao check`. `cctao help` prints the same list. What each command
prints, and its exit codes, are in [`OUTPUT.md`](OUTPUT.md).

## The commands

| Command | What it does |
|---|---|
| `cctao check [--rules <path>] [--base <rev> [--added-lines]] [--kind quality\|security] [--json] [<path>...]` | Runs every rule's engine and prints the report |
| `cctao rules [--rules <path>] [--json]` | Reads and checks the rule file; lists each rule, whether it is available (its engine, version and the flags it uses), the baseline rules that are not applicable here with why, the exceptions in force and those expired, and whether approvals are checked. Runs no engine |
| `cctao rules --loosened --base <rev> [--rules <path>] [--json]` | Lists how the rule file was loosened since that commit: a rule gone, a severity lowered, paths narrowed, an exception added or its date moved later, a baseline set dropped, and the rest in [`OUTPUT.md`](OUTPUT.md#cctao-rules---loosened). Runs no engine |
| `cctao baseline test [--set <name@version>] [--json]` | Tests the rules of the baseline sets built into `cctao` on the cases each set carries, each case in a throwaway git repository. With no `--set` it tests every set it carries, all ready (`comments@1`, `comments@2`, `house@1`, `house@2`, `standard@1`, `standard@2`, then `standard@3`: 274 rules); `--set` tests the one set it names, such as `--set standard@1`. Reads no rule file and checks nothing of yours |
| `cctao state [--json]` | Shows the state folder and what each file in it holds (see [`STATE.md`](STATE.md)) |
| `cctao state off\|on` | Turns recording off or on: writes `state = false` or `state = true` in `~/.config/cctao/config.toml` |
| `cctao stats [--since <period>] [--json]` | Tokens saved, per repository and in total, from the savings log (see [Tokens saved](OUTPUT.md#tokens-saved)) |
| `cctao import ruff [--rules <path>] [--dry-run \| --restore]` | Moves the project's ruff settings (the first `.ruff.toml`, `ruff.toml` or `pyproject.toml` `[tool.ruff]` from the rule file's folder up to the top of the repository) into the rule file: one rule per selector, the project's ignores as each rule's `ignore` and `per_file_ignores` params, the other settings into `tao-ruff.toml` beside the rule file. `ruff.toml` or `.ruff.toml` is renamed to `<name>.old`; `pyproject.toml`'s `[tool.ruff]` tables are cut into `pyproject.toml.ruff.old`. Records each import in `~/.local/state/cctao/imports.jsonl`. `--dry-run` prints what it would do and changes nothing; `--restore` puts the settings back |
| `cctao install [--no-place] [--target claude,codex,grok] [--mode skill] [--location local] [-y]` | Wires the harness skill, and copies the binary to `~/.local/bin/cctao` unless `--no-place` is given (see [Wire it into an AI coding harness](../../README.md#wire-it-into-an-ai-coding-harness)) |
| `cctao uninstall` | Restores every open `cctao import ruff`, then removes what install placed |
| `cctao help` | The usage text. Also `--help`, `-h`, or no arguments. `cctao <command> --help` (or `-h`) prints that command's usage alone |
| `cctao --version` | The version and the commit |

| Flag | Meaning |
|---|---|
| `--rules <path>` | The rule file to read. Without it: `tao.toml` at the top of the git repository that holds the current folder |
| `--base <rev>` | A commit, branch or tag. Only the findings the change since it caused are reported: each rule that found something is run again on that commit with the same paths, and a finding it already had there is left out. Change rules (the git engine, ast-grep count mode) are not run on the base. A rule that fails or is not available on the base is failed, `on the base <commit id>: <why>`, exit 5. Without it, a rule with `only_with_base = true` reports nothing and is not applicable (counted in text, listed in `not_applicable` in JSON). With `cctao rules --loosened`, the commit whose rule file the working one is compared with |
| `--added-lines` | Only with `--base`: keep a finding only on a line added since that commit (lines that differ between it and your working tree, committed or not, and every line of an untracked file git does not ignore); nothing runs on the base. Without `--base` it is exit 2, `--added-lines needs --base <rev>` |
| `--kind quality\|security` | Run only the rules of that kind. `--kind security` is the security rules alone over the tree |
| `--json` | Print the report as one JSON object on one line |
| `<path>...` | Files or folders. Findings are cut to these paths, and each engine that can be given paths runs on them alone; a rule with no file under them is not applicable ([`ENGINES.md`](ENGINES.md#what-holds-for-every-engine) says how each engine is narrowed) |

Flags come after the command. Every finding's path in a report is relative to the rule file's folder. With no
paths given, `cctao check` covers the whole tree even when you start it in a subfolder. A path you give is taken from
the current folder and must be inside the rule file's folder. With `--rules`, `cctao` also works outside a git
repository; only `--base` needs git.
