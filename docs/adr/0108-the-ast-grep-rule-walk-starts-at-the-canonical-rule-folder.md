# 0108. The ast-grep rule walk starts at the canonical rule folder

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's pick (#15180), from Coord-engines #15178 while building
  engines-tao4-repo-links (coded at dc92af3c).
- Spec change: SPEC-engines, "ast-grep check path": the no-link walk that opens a rule's YAML starts at the rule
  file's folder made canonical, not at the root.

## What changes
- The spec said the YAML is opened "from the root (`/`; on Windows the drive root) down through the rule file's
  folder" without following a link. The code starts at the rule file's folder made canonical (`rule_folder.rs:6`,
  `resolve_dir`, then `read_rule_yaml.rs:7-8`). Links above that folder are followed once, by the resolve, and
  nothing below it is followed.
- The spec now says what the code does. No code change.

## Why
- **A literal walk from the root fails on ordinary machines.** On macOS, `/var` and `/tmp` are links, so every
  repository under them would fail every ast-grep rule.
- **The rule file is read through the same folder.** A link above that folder already decides which rule file
  cctao reads. Refusing the same link for the YAML beside it guards nothing.
- **Below that folder the walk is unchanged.** A link there could lead a rule's YAML out of the rule file's folder,
  and it is still refused.

## Not chosen
- **The walk from the root:** it fails every repository whose path passes through a link, for no gain.
