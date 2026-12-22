# 0077. A version word may start with v

- Date: 2026-12-22
- Decided by: Orc-Tao (#11465), answering Coord-engines #11463 on Kong's question. No document settled it. Written
  from engines' `version_word` on zone/engines.
- Spec change (SPEC-engines-common, The version): the shared reader takes, from a probe that exited 0, the first
  word of the first non-blank stdout line that starts with a digit, or with `v` and then a digit. It drops that `v`
  and any trailing `,` or `)`. cli's validation reader does the same.

## What a user sees
An engine built from source or by `go install` that prints `v1.7.12` (actionlint does) is read as version 1.7.12.
It is checked against the tested lines and shown in the report like any other, rather than being missed or read
from a later word.

## Why
- The `v` is how many Go and source builds print a version. Without it the reader skipped that word and took the
  next word starting with a digit, if any.
- A word starting with `v` counts only when a digit follows, so a word such as `version` is never taken.
