# 0100. Five details of the gitleaks guard and the ast-grep probe

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Coord-engines asked these while ordering the fix for ADR 0095
  (#14838), from Kong's findings on engines' squash qpkwvkzu. This text first sat in ADR 0095 as a later section;
  it moved here because each new decision is its own ADR (Kong #15136).
- Spec change: SPEC-engines, "A gitleaks exception outside the rule file fails the rule" and "ast-grep loads no
  native code from the repository".

## What changes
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

## Why
- Each answer keeps cctao reading what the engine reads, and refusing only what could excuse a finding (ADR 0093,
  0095).

## Not chosen
- **Refusing a narrowed path's `.gitleaksignore`:** gitleaks never reads it in the folder run, so the refusal would
  fail a rule over nothing.
- **Probing ast-grep's version without the flag:** the probe would read an sgconfig that can load native code.
