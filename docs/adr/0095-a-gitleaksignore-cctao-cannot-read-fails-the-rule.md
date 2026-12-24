# 0095. A .gitleaksignore cctao cannot read fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Kong found it in engines' squash qpkwvkzu, severity 2 security
  (#14812), and Orc referred it (#14820).
- Spec change: SPEC-engines, "A gitleaks exception outside the rule file fails the rule", gains one case: a
  `.gitleaksignore` in the rule's folder that is a file, or a link to one, and cannot be read.

## What changes
- `suppression_why.rs:11` reads `.gitleaksignore` through `regular_text`, which gives nothing when the read fails.
  The file was then treated as listing nothing, so one that lists a finding went unrefused, and gitleaks could drop
  findings the rule file never excused.
- Such a file now fails the rule before gitleaks runs, naming the file and the read error.
- One that is not there, or that gitleaks skips (a folder, a link to one, a dangling link), still lists nothing.

## Why
- **The rule file is the only home for an exception** (product rules). The guard exists to keep `.gitleaksignore`
  from being one.
- **What cctao cannot read, it cannot vet.** ADR 0094 settled this for a gitleaks config in the extend chain, and
  ADR 0093 for an sgconfig. The ignore file is the same kind of input.
- **Failed, not not available:** gitleaks is there. The run could not be made as the rule file asks.
- **Only what gitleaks would read is refused.** The gitleaks row of SPEC-engines' "Narrowed by" table already says which
  `.gitleaksignore` gitleaks reads: a file or a link to one. Refusing a folder gitleaks skips would fail a rule over something that
  excuses nothing.

## Not chosen
- **Treating it as empty (the code as it was):** it is the hole.
- **Running gitleaks and reading its findings anyway:** gitleaks may read the file cctao could not, so the report
  can read clean while a secret is there.

## Settled with it
Coord-engines asked these while ordering the fix (#14838), from Kong's findings on qpkwvkzu.
- **A narrowed path's own `.gitleaksignore` is not checked** (#14838 a; Coord-engines' pick was to refuse it).
  - A path that holds one already makes the rule run over the folder.
  - gitleaks 8.30.1, probed: a fingerprint listed in `sub/.gitleaksignore` is honoured by `gitleaks dir sub`, and
    not by `gitleaks dir .`.
  - So that file excuses nothing, and refusing it would fail a rule over nothing.
- **The version probe passes `--custom-languages ignore` too** (qpkwvkzu#1; Coord-engines' pick was to reword ADR
  0093's line to "every scan").
  - ast-grep 0.51.3, probed in a folder whose sgconfig declares `customLanguages`: `ast-grep --version` prints
    "custom languages are ignored", so it reads the sgconfig.
  - It takes `--custom-languages ignore` before `--version`.
- **No `since` row for `--custom-languages`** (qpkwvkzu#3). The version that brought it is unverified. An older
  ast-grep fails on the unknown flag before it reads anything, which is safe and is not clean.
- **"As text" means UTF-8 for a gitleaks config** (qpkwvkzu#5). TOML is UTF-8, and a lossy read can change a key,
  so a config whose bytes are not UTF-8 is refused like one whose read fails.
  - `.gitleaksignore` keeps a lossy read. Any line that is not empty and not a `#` comment lists a finding, so stray
    bytes can only make cctao refuse more.
- **The whys put the file in backticks** (qpkwvkzu#6), as the guard's other whys already do.
