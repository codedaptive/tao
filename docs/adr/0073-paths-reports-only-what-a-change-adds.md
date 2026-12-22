# 0073. paths@1 reports only what a change adds

- Date: 2026-12-21
- Decided by: Bob, 2026-12-21 23:35, through creator #11276: "report only matches the change adds; a separate rule
  set; tao.toml adopts it, warn-only." The last two confirm ADR 0069. The first reverses ADR 0069's pick of every
  string in the code.
- Spec change (SPEC-baseline, paths@1): each `tm-paths-hardcoded-<lang>` rule is `only_with_base = true`. "Not
  chosen" now lists reporting every existing string.

## What a user sees
`cctao check --base <commit>` warns on each hardcoded path a change adds. A plain `cctao check` lists the paths@1
rules as not applicable ("reports only what a change adds; run with --base"), so a repository's existing strings
bring no warnings.

## Why
Bob's ruling. A set that reports only new strings asks no clean-up of code already written, as house@2's
citation rules and the comment rules do (SPEC-baseline).
