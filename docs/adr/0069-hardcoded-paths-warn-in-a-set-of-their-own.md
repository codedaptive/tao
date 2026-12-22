# 0069. Hardcoded paths warn, in a set of their own

- Date: 2026-12-21
- Decided by: Bob, 2026-12-21, through creator #11077 (Orc #11078): a warn-only set that flags string literals
  holding a home path (`/Users/<name>/...`, `/home/<name>/...`), `~/devlop/...` or `codeteam-jj`, on by default in our
  repositories as a warning, with test folders skipped. The set's name, engine and test globs are the designer's,
  from that brief.
- Spec change:
  - SPEC-baseline, "What the baseline is": four sets, `paths` added.
  - SPEC-baseline, new section "paths@1: hardcoded paths warn": eight ast-grep rules `tm-paths-hardcoded-<lang>`
    over string literals, warnings, not `only_with_base`, tests left out by each rule's `exclude`; who takes it;
    WO-rules-paths-set and WO-orc-tao-toml-paths.
  - SPEC-baseline, "Not chosen": ripgrep, only-what-a-change-adds, and a house version.

## What a user sees
A repository that takes `paths@1` gets a warning for each string in its code that names a home folder, `~/devlop/`
or `codeteam-jj`, at the string's line, with a fix that says to read the path at run time. Tests and fixtures are
not reported. Nothing is refused.

## Why
- **ast-grep, string literals only:** Bob asked for string literals. ast-grep reads them per language; ripgrep would
  also find comments (already the comment rules' finding), docs and config files.
- **Every string, not only what a change adds:** the strings already in the code are the work to find. A warning
  costs no landing, and under `--base` the comparison still shows only the new ones.
- **A set of its own:** it goes beside standard, house or comments with no shared id. house@3 is held for the
  spec-follows-surface rules (ADR 0043).
- **Tests by `exclude` globs:** test code is where a fixed path is often meant. The globs follow the folders and
  names each language uses; a Rust `#[cfg(test)]` module inside a code file is in the rule's `leaves`.
- **Our rule files take it:** "on by default in our repos". Tao's Rust outside its tests and the sets' cases
  holds no such string (develop 1625a978), so Tao's own findings start at none.
