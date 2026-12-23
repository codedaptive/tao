# 0086. A per_file_ignores glob that starts with / is passed as written

- Date: 2026-12-23
- Decided by: the designer while Bob was away. It takes engines' pick (#13642), on Kong's question about engines'
  squash nkwustsm, which Kong approved.
- Spec change: SPEC-engine-settings, 1. The merge. A Tao `per_file_ignores` glob that starts with `/` is an absolute
  path, as ruff reads it.
  - It is passed to ruff as written, never rewritten to the settings file's folder.
  - Across drives or shares it is not refused (ADR 0085). Only a glob with a `/` that is not at its start is
    rewritten, so only such a glob can be refused.
  This states what engines already does (`rebased_silencer.rs:8`).

## What a user sees
Nothing changes. A glob such as `/srv/app/legacy/*.py` silences what ruff matches with it, as before.

## Why
- **Rewriting would change its meaning.** ruff joins a per-file glob to its project folder. An absolute path stays
  as it is, whatever folder it is joined to, so it names the same files from the rule file's folder and from the
  settings file's folder. Putting a prefix in front of it would make it name nothing.
- **No relative path is needed, so drives do not matter.** ADR 0085 refuses a glob only because no relative path can
  name the file from another drive. An absolute glob needs none.
- **ruff judges the glob.** SPEC-engine-settings already leaves a `per_file_ignores` glob to ruff ("cctao does not
  compile it; ruff judges it"). How ruff reads a leading `/` is ruff's answer.

## Not chosen
- **A Problem when the rule file is read:** an absolute glob ties the rule to one machine's folders, and a rule file
  could warn about that. Nobody has asked for it, and it would refuse rule files that work today. It can go on a
  later list if a team trips on it.
