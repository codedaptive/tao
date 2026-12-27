# 0143. Import stops on a home folder that is not absolute

- Date: 2026-12-27
- Decided by: Orc-Tao, where the spec left it open (#18049), on Kong's question on cli otxrrrlv relayed by
  Coord-cli #18047. It extends ADR 0140's rule for a home folder that is not absolute. The designer chose the
  `--dry-run` case and wrote the text.
- Spec change: SPEC-platforms, The home folder. The unset row names `cctao import ruff` as built, and the
  not-absolute row adds it.

## What changes
- **`cctao import ruff` and `--restore` stop with exit 2 on a home folder that is not absolute,** with ADR 0140's
  why, `HOME is not absolute (<value>)`, and its fix. On Windows they name USERPROFILE.
- **The unset row now names import as it is built:** import and `--restore` already stop with `HOME is not set: the
  import record cannot be written`.
- **`--dry-run` runs in both cases,** as it already does on an unset home.

## Why
- **The import record belongs with the install record** (SPEC-engine-settings, The record). Uninstall restores every
  import from it, and install and uninstall already stop on a home folder that is not absolute. A record written
  through such a home could land anywhere, and the uninstall would find no record there to restore from.
- **`--dry-run` reads and writes nothing under the home.** Stopping it would refuse a command that cannot do the
  harm the rule prevents. It also runs today on an unset home, and the two rows should agree.
- **No override** (ADR 0141): a home folder that is not absolute cannot authorize itself.

## Not chosen
- **Stopping `--dry-run` too** (Orc-Tao's first order, #18049). It would make a home that is not absolute stricter
  than an unset one for a command that touches neither.
