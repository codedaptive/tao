# 0062. report exports only what cli calls

- Date: 2026-12-19
- Decided by: Bob, house design rules 1 and 2 (2026-12-13) and milestone tao 1 (house-rule test clean-up, creator
  #8343), as built by report's wave4-report-pure (squash zywrzxzy, c3d49d2d; Orc-Tao #9154, Kong's fix-forward).
  The wording was the designer's call.
- Spec change: SPEC-report, "Interface: report's own Oid, its error, and the base filter" and "Interface: the
  approval check". Six public names leave report's interface:
  - `fold_added_files`, `keep_added`, `split_by_exceptions` and `set_aside_why` are now report's own (`pub(crate)`);
  - `build_report_compared` and `build_report_with_no_files` are deleted. The `_checked` entries are the only
    builders, and a caller with nothing checked passes `ApprovalCheck::default()`.

## Why
- No crate outside report calls the four filters. A public name nobody else calls is interface that has to be kept
  and documented for nothing (house rule 2: the interface is the only way in, so it holds only what callers use).
- The two builders without `check` only passed `ApprovalCheck::default()` to their `_checked` forms, and no caller
  remained. Code no caller uses is removed (global rule 1).
- `keep_caused` and `build_report_with_no_files_checked` each asked git for the added lines in their own way. They
  now share one function in report (house rule 1: one copy, at the lowest level).
- Effect: when two git questions fail in one run, which error is reported can change. `keep_caused` now asks
  `added_lines` before `changes`, and `build_report_with_no_files_checked` asks `changes` before the untracked
  entries. The spec names no order, so this changes no promise.
