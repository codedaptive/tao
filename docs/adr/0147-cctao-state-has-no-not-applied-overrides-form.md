# 0147. cctao state has no not-applied overrides form

- Date: 2026-12-27
- Decided by: the designer while Bob was away. Kong found the form unreachable in his check of cli's fix-forwards,
  and Coord-cli passed it on (#18380).
- Spec change: SPEC-cli, WO-cli-state. The `overrides:` line loses `overrides: not applied: <why>`, and the JSON
  `overrides` object loses `not_applied`.

## What changes
- `cctao state` shows the user's config's settings in force, or `none`. It no longer promises a line for a config
  that is not trusted.
- Its JSON `overrides` is `{"in_force": [...]}`.

## Why
- **No path produces the form.** The user's config is not trusted only when it lies inside the repository being
  checked, or when the home folder's variable is unset or not absolute (SPEC-cli, Where a setting is set).
  - `cctao state` checks no repository.
  - With no home folder, state shows no config at all.
  - With a home folder that is not absolute, state stops with exit 2 before it reads anything (SPEC-platforms).
- **A spec line nothing can produce is a promise no test can keep.** A JSON key that is always null is the same
  promise in another form.

## Not chosen
- **Checking trust in state against the current folder's repository.** Each command that applies a setting checks
  trust against the repository it checks. A not-applied line from state would describe whichever folder state ran
  in, which need not be the repository a later check runs on.
- **Keeping `not_applied` as an always-null key** for the shape's sake. Nothing reads it, and the shape is new.

## Unchanged
- `cctao check`, `cctao rules` and `cctao import ruff` still print `cctao: overrides in <file> not applied: <why>`
  on stderr when the config is not trusted (ADR 0144).
