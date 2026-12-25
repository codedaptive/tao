# 0130. A base failure keeps its errors under one base line

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-cli #16261 (cli-failed-errors, set failed-errors, Orc
  #16236). Coord-cli's pick is taken, with one line added.
- Spec change: SPEC-cli, the `--base` run. A rule that failed on the base carries the base outcome's `errors`.

## What changes
- **What the spec already said** (SPEC-cli): a rule that fails or is not available on the base is `Failed`, with the
  stderr `on the base <id>: <why or stderr>`. It said nothing about `errors` (ADR 0126).
- **The base Failed now carries the base outcome's `errors` unchanged.** So a clippy build that fails on the base
  keeps every failed member's first error line in `stderr_tail`, as on the head.
- **When there are errors, one line `on the base <id>:` comes before them.** The stderr's own prefix sits on its
  first line. With `--keep-going` and many broken members, cargo prints more than 20 "could not compile" lines, so
  the report's 20-line tail drops that first line. The kept error lines would then not say they came from the base
  commit.
- **A base not-available,** and a base failure with no errors, has empty `errors`.

## Why
- The `on the base` marking exists so a reader never takes a base failure for a head one. The lines the report
  keeps uncut have to carry it too.

## Not chosen
- **Errors unchanged with no base line** (the pick as sent): the marking is lost whenever the stderr tail is cut.
- **Prefixing every error line:** it would lengthen each line and change the line format Land reads, where one
  heading line says the same.
