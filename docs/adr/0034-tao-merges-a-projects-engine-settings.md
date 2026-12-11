# 0034. Tao merges a project's own engine settings, imports them, and puts them back

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6889, answering tao-config-ignores and tao-check-config: "Tao merges
  its ruff rules with the project's own ruff settings (select, ignore, per-file-ignores and the rest). (1) By default
  the project's settings win where the two disagree; a Tao preference flips that so Tao's rules win. (2) A command
  imports the project's ruff settings into Tao's rules and renames the project's ruff file to <name>.old ... (3)
  Uninstall restores the project's ruff settings exactly as they were. Same pattern for the other engines' own config
  files where it applies." The details are the designer's.
- Spec change: new SPEC-engine-settings. SPEC-rules gains `settings_win`, SPEC-engines gains ruff's `ignore` and
  `per_file_ignores` params, and SPEC-cli gains `cctao import ruff`, `imports.jsonl` and the restore in uninstall.
  - One merged ruff run. A code only the project selects is reported under `ruff-project`.
  - Every finding a silencer took out, from either side, counts as silenced, and each such silencer as an exception
    in force.
  - The import moves select and silencers into rules, and the other settings into `tao-ruff.toml`. It renames the
    ruff file to `.old`, or cuts `[tool.ruff]` byte for byte out of `pyproject.toml` into `pyproject.toml.ruff.old`.
  - Restore, and uninstall, put the project's settings back byte for byte.

## Why
- Before this, a project's `per-file-ignores` silenced findings that the report never counted, and adopting cctao
  meant restating the project's selection in `tao.toml`: two rule systems. The blind readers of round 2 (creator
  #6778, point 5) asked for neither.
- Counting what the settings silenced keeps "every report counts the exceptions in force" true with the merge in
  place. ruff resolves its own selectors and globs, so cctao reads ruff's answer and implements no rule of ruff's.
- The record and the byte-exact cut make (3) possible even after the project edits `pyproject.toml`.

## Not chosen
- `check = "config"` and emptying config ignores at run time (the designer's picks in tao-check-config and
  tao-config-ignores): Bob chose the merge and the import.
