# 0153. Tao passes a worker allowance to engines that support it

- Date: 2026-12-30
- Decided by: Bob, approving the standalone worker allowance ("Both are approved.") and directing delivery on
  the active line ("sorry if 1.3.0 is already active branch do the work there and release I missed that note").
- Spec change: SPEC-cli, Engine worker allowance; SPEC-engines, Engine worker controls.

## What changes

The caller can set `CCTAO_JOBS` for a check. cli validates it once. Engines receives the allowance as data,
chooses the supported control for each launch and preserves the caller's explicit engine settings. cli reports
which engines had a known limit within the allowance and which had no reliable bound. Diagnostics go to stderr so
programs that consume the report see the same stdout and JSON. An invalid value warns once and otherwise
behaves like an absent setting.

## Why

A build queue can assign slots without knowing how many workers each tool starts inside a slot. Passing the
allowance to the engine doing the work lets it size its own worker pool. Counting processes would give false
assurance: one SwiftLint process can use several workers. An approximate thread request or a caller's larger
limit is not evidence that the allowance held either.

The allowance belongs to the caller, not to repository policy or a user's saved preferences. Leaving it unset
preserves standalone behavior. A tool without a worker control still checks its rules; a missing bound is not a
missing check.
