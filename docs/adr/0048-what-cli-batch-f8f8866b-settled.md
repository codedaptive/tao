# 0048. What cli batch f8f8866b settled: run keys, skipped files, version warnings, the raw-output words

- Date: 2026-12-12
- Decided by: the designer, from what cli built in batch f8f8866b (ADRs 0040, 0041, 0042, 0045) and its
  doc-wording report (Orc-Tao #8165). Each takes the lane's pick. None changes what Bob decided in those ADRs.
- Spec change:
  - SPEC-savings, Once per session: the key's form (the rule id, the engine, the checked files with their hashes,
    then the read files with theirs). A run whose read files are not known gets no key and counts as new. Keys
    written before the read files joined the key match no run, so each run counts once more.
  - SPEC-savings, The numbers: "the raw output" in the line, the help and `cctao stats` names B as ADR 0040
    counts it. The words stay.
  - SPEC-cli, check: `skipped` comes from the head's runs only; under `--base` the base run adds none. The newer,
    older and unreadable-version warnings are given only for an engine that ran (`cctao check`, `cctao baseline
    test`) or that `cctao rules` found. SPEC-engines-common says the same where the warnings are defined.
  - SPEC-cli, rules: each rule's own availability (`engines::rule_availability_in`), not its engine's (ADR 0045).
  - SPEC-report, WO-report-1: `report::Skipped` and `Report::with_skipped` are named as the interface cli uses.

## Why
- Unknown read files: a key without them could match a run whose config changed. Counting the run again errs
  toward counting, as a file cli cannot read already does (SPEC-savings, A shared run). Old keys not matching costs one recount per
  run in a session that spans the change, and never hides a run.
- The raw-output words: B is still what the engine runs print, now limited to the rules. The line's exact words
  were set with Bob (2026-12-10). Changing them would change the line, the help, the stats sentence and their
  tests, for no gain in meaning.
- Skipped from the head only: the report is about the tree being checked. A base file an engine could not read
  says nothing about that tree, and the base run only gives findings to compare against.
- Warnings only for an engine that ran or was found: the warning says "its findings may differ". An engine that
  gave no findings, or that `cctao rules` could not find, has nothing to differ.
- `report::Skipped` and `Report::with_skipped` are public and called across crates, so the spec names them
  (ADR 0043).
