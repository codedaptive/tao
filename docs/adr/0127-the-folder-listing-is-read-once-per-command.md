# 0127. The folder listing is read once per command

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16210. It follows Coord-engines #16205 on
  mlzxqvqu#3 and two Kong items: the folder is listed before the memo opens (`run_rules_counted_with.rs:24`,
  `listed_at.rs:12-13`), and the no-file rules are listed outside it. Orc's picks are taken.
- Spec change: SPEC-engines, beside the version probe's memo. A new bullet says git's listing of the rule file's
  folder is read once per command.

## What changes
- **One listing per command.** git's listing of the rule file's folder is taken at most once per `cctao` command,
  and reused from a memo:
  - the listing is tracked files, and untracked files that are not ignored;
  - the memo is made by the program per command and passed with the ports, like the probe's memo (SPEC-engines,
    `version_in`).
- **The memo is at the listing function.** Every caller reads the same memo: the no-file check, and every engine
  handed cctao's file list or git's files. Each filters it as its own line says. ast-grep's ADR 0120 filter of
  dot-named paths stays ast-grep's.
- **cli shares it.** cli passes the same memo to its no-file check and to the run.
- **A failed listing is remembered as a failure,** so every rule that needs it fails the same way.

## Why
- **House design rule 1:** the memo lives at the lowest level that covers all its callers. A memo for ast-grep alone
  would leave the other engines listing the folder again.
- **One command, one answer:** the version probe's memo already has that lifetime (SPEC-engines:44-47). The listing
  is the same kind of fact.
- **The no-file outcome and the run see one listing.** A file added between two listings can no longer make the
  no-file check and the run disagree.

## Not chosen
- **Once per public engines call:** cli calls engines twice in one check (the no-file rules, then the run), so git
  would still list the folder twice, and the two calls could see different listings.
