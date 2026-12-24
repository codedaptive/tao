# 0098. A repository read follows a link only where the engine does

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4. Orc's controls report rated the gap severity 2
  (`Orc-Tao/ledger/reports/tao4-controls-report.md:46-50`). Orc's revised pick, made after my point on ADR 0089 and
  0091, is taken (#14649 and Orc 04:02).
- Spec change: SPEC-engines-common gains "Links in what cctao reads from the repository".

## What changes
- host's `Disk` reads (`read_text`, `read_bytes`, `read_info`, `list`, `resolve_dir`, `resolve_file`) follow links.
  engines reads repository files through them in several places, while some spec lines require no link to be
  followed. The spec had those lines case by case but no rule saying which reads they cover.
- The rule now says it. A file cctao reads for itself is read without following a link. A file cctao reads because
  an engine will read it is read as that engine reads it.
- engines checks each read Orc listed against the rule in its fix order, with the file:line list Kong reads:
  `settings_not_read.rs:40`, `run_hadolint.rs:43`, `run_mypy.rs:42`, `options_files.rs:102`, `rule_yaml_path.rs:7`
  and `run_cargo_metadata.rs:20`. A read of the first kind that follows a link today is the bug.

## Why
- **A link pointing out of the repository is the danger** when cctao trusts what it reads. For cctao's own reads it
  can stop there.
- **For an engine's settings, cctao has to see what the engine sees.** The gitleaks guard (ADR 0094 to 0097) and the
  ruff merge (ADR 0091) are only right when they read the same file the engine reads, link or not. ADR 0089 already
  ruled this for gitleaks.

## Not chosen
- **Refusing every link in every repository read** (Orc's first pick): it breaks the guards and the merge, which
  would then vet or merge a file other than the engine's.
- **Following every link:** cctao's own reads would trust whatever the link points at.

## Settled with it
- 2026-12-24, Orc #15108, from engines' preflight for its links order, the designer while Bob was away: ADR 0098
  listed ast-grep's sgconfig as a file cctao vets, but cctao has read it through `read_single_link` since ADR 0093
  (`sgconfig_refusal.rs:10`), following no link. That stays, and the spec now says so. It is stricter than the rule
  for vetted files, and safe: where cctao cannot vet the sgconfig it runs no ast-grep rule, so it never vets a file
  other than the one ast-grep reads. No code change.
