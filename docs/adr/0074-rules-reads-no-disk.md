# 0074. rules reads no disk; RuleFile::folder_of is the one home of a rule file's folder

- Date: 2026-12-21
- Decided by: Orc-Tao (#11259), under Bob's house design rules 1 and 3 (2026-12-13), in tao 1's wave 2
  (rules-read-removal, Coord-rules #11341). Kong asked for the record.
- Spec change:
  - SPEC-rules: `RuleFile::read` is removed. Callers read the rule file's text through `ports::Files` and call
    `RuleFile::parse_at`. A new public `RuleFile::folder_of(path) -> &Path` gives the folder a rule file at `path`
    belongs to: its parent, or `.` when the parent is empty or absent. `parse_at` parses with it.
  - SPEC-layers: the owed item "rules reads the rule file from disk" is closed. The allowlist line names only
    engines' two rows, since report's ccvcslib row went with wave 4.
  - SPEC-engine-settings: the import reads its result back and parses it with `parse_at`.

## What a user sees
Nothing changes: the same rule files give the same rules and Problems.

## Why
- rules is `pure` (SPEC-layers): it depends on nothing and touches no disk, so the read belongs to the program,
  through the `Files` interface (house design rule 3).
- The rule file's folder was worked out in more than one place. One public function in rules is where every
  caller now gets it (house design rule 1).
