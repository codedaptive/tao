# 0120. cctao hands ast-grep the files git lists

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on four points from engines-tao4-astgrep-gitignore (Coord-engines
  #15537; built to Orc's ruling #15404; change review PASS, Kong's request check CLEAR). Points 1, 2 and 4 are taken.
  Point 3 is settled by SPEC-engines' existing "No file under the paths" line, against the pick.
- Spec change: SPEC-engines, the narrowing section. A new bullet says which files cctao hands ast-grep and what a run
  with none of the rule's language gives. The `languageGlobs` limit now also covers a whole run's no-file check.

## What changes
- **Point 1, the file list.** ast-grep is handed the files git lists under the rule's folder (tracked, and untracked
  but not ignored), leaving out any path with a dot-named part. A whole run hands all of them; a narrowed run hands
  only the rule language's files under the paths. Outside a git repository the rule fails; submodule and nested
  repository contents are not handed over. The spec had no line for this: Orc's ruling cited lines about base-copy
  links.
- **Point 2, `languageGlobs` in a whole run.** A whole run decides "no file" from the extensions ast-grep gives the
  rule's language. A folder whose only files of that language come through an sgconfig's `languageGlobs` now reads
  `no file its engine checks`. That is the limit SPEC-engines already names for a narrowed run, now for a whole run
  too.
- **Point 3, a narrowed run with no file of the language.** The pick gave `no file its engine checks`. For a
  repository's own rule that reads as covering nothing, exit 6 (report's `out_of_play`). SPEC-engines says a rule
  with no file under the paths is not applicable, with the why "no file of the rule under the paths given", and
  never covers nothing, because the rule file is not at fault. ast-grep's files for that check are its language's
  extensions (the per-engine list). So the narrowed run gives that why.
- **Point 4, ast-grep absent.** A rule with no file of its language reads "no file", not "not available", as for the
  other listed engines. SPEC-baseline's order already puts no file before not available.

## Why
- **The spec follows what was built** (point 1), and the limit is stated rather than silent (point 2). The outcome
  is never clean.
- **The narrowed no-file outcome is one for every engine** (point 3). A narrow check over paths with no file of the
  rule must not blame the rule file.

## Not chosen
- **Reading `languageGlobs` from the sgconfig to widen the language's files:** more accurate, but new work. It goes
  to the next review, with whether dot-named paths should be in scope (Orc #15405).
