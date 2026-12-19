# What cctao keeps

The files `cctao` writes on your own disk, outside the repository it checks, and how to read, bound and turn
them off. The savings log and the tokens-saved estimate are in [`OUTPUT.md`](OUTPUT.md#tokens-saved), and the
telemetry line field by field in [`OUTPUT.md`](OUTPUT.md#the-telemetry-file). None of these files leaves your
machine: `cctao` has no network code.

## The state folder

cctao keeps its files in `~/.local/state/cctao` (`%USERPROFILE%\.local\state\cctao` on Windows): `savings.jsonl`,
`telemetry/<root>.jsonl` (one per repository), `sessions/<session>.keys`, `installed` and `imports.jsonl`. `cctao state` shows where
that folder is and what each file holds; `--json` gives the same as one object. After one `cctao check` in a
repository with one commit, with your home folder in place of `/Users/you`:

```
$ cctao state
state folder: /Users/you/.local/state/cctao
recording: on (turn off: cctao state off)
config: /Users/you/.config/cctao/config.toml (missing: defaults)
savings log: /Users/you/.local/state/cctao/savings.jsonl, 8 lines, 1 KB, last 2026-12-11T01:32:45Z
  each line: time, folder, verb, output and baseline tokens, session
telemetry: /Users/you/.local/state/cctao/telemetry, 1 repositories, 532 B in all
  7defe86c7f0fbf4063ec0956e36732c6cfeb800c  1 lines, 532 B, last 2026-12-11T01:32:45Z  /path/to/tao-demo
  each line: time, version, folder, head, base, base mode, kind, paths, exit, engines, and each rule's state with its findings' path, line and message
session keys: /Users/you/.local/state/cctao/sessions (none)
  each line: a rule, its engine, and hashes of the files its run read
install record: /Users/you/.local/state/cctao/installed (none)
import record: /Users/you/.local/state/cctao/imports.jsonl (none)
  each line: time, folder, the rule file, the ruff settings file renamed or cut, the cut tables' bytes and offsets, each written file's hash; or the import a restore closed
bound: each log 16 MiB, one older file kept; keys files unchanged for 30 days removed
```

- **What a line holds:** a savings line has the time, folder, verb, output and baseline tokens and session. A
  telemetry line has the time, version, folder, head, base and its mode, kind, paths, exit, engines, and each rule's
  state with its findings' path, line and message. A keys line has a rule, its engine and hashes of the files its
  run read.
- **The bound:** each log holds at most 16 MiB. A line that would pass it renames the file to `<name>.1`, replacing
  the old one, so each log takes at most 32 MiB. When `<name>.1` is a link or not a regular file the rename is
  refused and nothing is written. A keys file past 16 MiB starts anew, and keys files unchanged for 30 days are
  removed when a check writes keys.
- **The switch:** `cctao state off` writes `state = false` to `~/.config/cctao/config.toml`, and `cctao state on`
  writes `state = true`; other keys and comments are kept, and a file that does not parse is exit 2 with "fix or
  remove <file>". A `config.toml` that is a symbolic link (on Windows any reparse point) or not a regular file, or a
  `.config` or `.config/cctao` that is a link or not a folder, is refused the same way, exit 2 with the why and "fix
  or remove <the entry refused>", and nothing is written; `cctao check` still reads the file through a link. With
  recording off, `cctao check` reads and writes nothing in the state folder: no savings line, no telemetry line, no
  keys, and `saved` counts 0. Its findings and exit code are the same. The install record is not recording: install
  and uninstall still write it, and neither is the import record: `cctao import ruff` writes a line for each
  import and each restore whatever the switch says.

## Outside the state folder

- **`~/.config/cctao/config.toml`.** `cctao check` reads it for two switches, `savings_line` and `state`. Only
  `cctao state off` and `cctao state on` write it.
- **What `cctao install` places.** A skill file, `SKILL.md` under `skills/cctao/` in each harness folder you choose
  (`~/.claude`, `~/.codex` or `~/.grok`, or the project's with `--location local`), and, without `--no-place`, a
  copy of the binary at `~/.local/bin/cctao`. It changes no harness setting. `cctao uninstall` removes what the
  install record names, and nothing else.
- **Temporary files.** Some engine runs, and a `--base` run that runs rules on the base commit (a copy of it), use
  files and folders whose names start with `cctao-` in the system's temporary folder; `cctao` removes them after
  the run.

## Removing them

`cctao uninstall` restores every open ruff import first, and leaves the savings log, the telemetry files, the
session keys and the import record. Delete `~/.local/state/cctao`
to remove them, and `~/.config/cctao` to remove the config.
