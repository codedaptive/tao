# 0114. A clippy allow naming the rule's own check fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#15302, from Kong's request check on
  engines-tao4-silencers part B). The pick is taken.
- Spec change: SPEC-engines, the clippy row and the `params.allow` bullet. A rule of one lint is passed
  `--force-warn=<check>`; a `warnings` rule keeps `--warn=warnings` with its allows after it. An `allow` that names
  the rule's own check is Failed before clippy runs, the why naming the param.

## What changes
- Under ADR 0107, clippy now passes `--force-warn=<check>` (`clippy_entry.rs:12` in part B), so `#[allow]`, `#![allow]`
  and a `[lints]` allow in `Cargo.toml` cannot hide the check.
- `--force-warn` also beats the rule's own `--allow=<check>`. As built, such a param was overridden in silence: the
  rule file said one thing and the run did another.
- A `warnings` rule is unchanged: `--warn=warnings`, then each allow, which wins and leaves that lint out of the rule.
  That is what the param is for.

## Why
- **The rule file's way to except a finding is an exception,** and every report counts the exceptions in force
  (product.md). An allow that names the rule's own check would except every finding of the rule without being
  counted.
- **Silently ignoring the param is no better.** The user wrote it meaning something; the why tells them what to write
  instead.

## Not chosen
- **Counting the allow as an exception:** it would be a second kind of exception, outside the one form the rule file
  has.
- **Letting the allow win again (no `--force-warn`):** that would bring back the code's own `#[allow]`, which ADR 0107
  turns off.
