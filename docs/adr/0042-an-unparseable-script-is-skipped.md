# 0042. A script ShellCheck cannot parse is skipped, not a failed rule

- Date: 2026-12-11. Accepted, built after the stop on new work lifts.
- Decided by: Bob, 2026-12-11, through creator #7701 (question tao-shellcheck-unparseable, from creator #7661 item
  2): "a script ShellCheck cannot parse is reported as skipped with its file and reason, and the rest of the rule's
  files are checked; it never fails the whole rule". The report's `skipped` list, and a rule whose every file is
  skipped staying Failed, are the designer's calls.
- Spec change: SPEC-engines-common, ShellCheck's files ("A script ShellCheck cannot parse is skipped"); SPEC-report,
  WO-report-1 (`skipped`, and `counts.skipped`). A script with merge-conflict markers is now skipped, not a failed
  rule.

## Why
- One unparseable zsh file in an unrelated folder failed the whole ShellCheck rule, hiding every other script's
  findings.
- The skipped file is listed with its path and the parser's reason, so it is never read as clean. What failed is
  one file, not the engine.
- A rule that skipped every file checked nothing, so it stays Failed rather than reading clean.
