# 0129. A config cctao cannot read fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16256. It follows Coord-engines #16252 and Kong
  on engines-tao4-sev3-late (squash mkmvtqow). Orc's pick is taken.
- Spec change:
  - SPEC-engines-common, "No silencer is honoured unseen": a new general line.
  - SPEC-declared-resolutions, "The files of an entry": names the dot-name exclusion. This is wording only, to
    match what ADR 0120 already applies to every file cctao hands ast-grep.

## What changes
- **Before:** no line covered every engine. The three readers the question named do not treat an unreadable config
  as absent (Kong #16281, at efecb10c):
  - `ruff_settings_file_in.rs:17` counts any read error other than not found or not a file as there;
  - `config_held.rs:7` counts any read error other than not found or not a folder as there;
  - gitleaks' `ignore_text.rs:9` returns nothing only when nothing is there.

  The gap that was shown is an unreadable `.swiftlint.yml` in the rule's own folder: it went into the reads list, but
  nothing refused it. If the engine can read what cctao cannot (another user, an ACL, a file cctao's read path does
  not follow), the engine applies its silencers unseen, which ADR 0107 forbids. engines' audit of the other
  `regular_text` callers may find more.
- **Now there is one line for every engine:**
  - a config the engine would read, which is there but which cctao cannot read as text, fails the rule before the
    engine runs;
  - the why names the file and the error;
  - "there" is what the engine would read, and a failed look counts as there (ADR 0111);
  - nothing being there is not refused.
- **engines takes it in one order:** the four sites above, and any other reader its audit of the `regular_text`
  callers finds.

## Why
- ADR 0094 already says this for gitleaks' extend chain, ADRs 0095 and 0097 for `.gitleaksignore`, and SwiftLint's
  nested configs are refused the same way. One general line replaces a case-by-case rule that would otherwise grow
  one engine at a time.
- An unreadable config is a fact about the run, so it is stated as a failure. Treated as absent, it can hide
  findings.

## Not chosen
- **Treating an unreadable config as absent, as the readers above did:** that is exactly the unseen silencer ADR
  0107 rules out.
- **A line per engine:** the rule is the same for every engine, and house design rule 1 puts it in one place.
