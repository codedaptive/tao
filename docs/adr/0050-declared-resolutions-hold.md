# 0050. A rule that each resolution ccting.json declares holds

- Date: 2026-12-12
- Decided by: Bob, in the brief "Jin refuses waste" (`~/dev_docs/forge-design/jin-refuses/BRIEF-2026-12-12.md`,
  17:00, creator #8250): "Tao (one lane): a rule that checks each declared resolution holds (file stem = its one
  function, no name twice)". Its form here is the designer's, while Bob was away (Orc-Tao #8256 asked for it). It
  is sent to creator for Bob's approval beside Ting's rule 68.
- Spec change: new SPEC-declared-resolutions. ast-grep gains a resolve mode, set by the param `resolve` (the path of
  `ccting.json`). ast-grep reads each module-level Python function's name. cctao reads Ting's `resolve` list and
  reports:
  - each file an entry declares that does not define exactly one module-level function named as the file declares;
  - each name two files of one entry declare;
  - each entry Ting cannot read.
- Spec change, 2026-12-17: SPEC-rules WO-rules-3 gains `glob_capture`, and SPEC-declared-resolutions' "The files of
  an entry" names it and says which split wins.

## Why
- Under the brief, Jin refuses rather than run everything when Ting cannot bind a call, and Ting binds a declared
  call only to exactly one target. A declaration that does not hold costs a refusal at test time. This rule names
  it at check time, at the file, with the fix. Dan's two `die.py` files are the case the brief names.
- **Which engine reads:** ast-grep already reads Python for Tao, and its count mode set the pattern: a mode chosen
  by a param, ast-grep's JSON read for positions and names, no source parsed by cctao. The comparison of a file's
  declared name with ast-grep's `NAME` is the adapter's, as count mode's arithmetic is. Ting itself is not the
  engine: Tao has no Ting adapter (ADR 0033), and the brief wants the check to stand apart from the binding it
  guards.
- **Reading `ccting.json`:** the declarations live there, and Tao points at a tool's own configuration rather than
  copying it (mission, What 2). Restating the globs in the rule's params would let the two drift. The file is
  JSON, so reading it parses no code.
- **"Its one function" read word for word:** a file holding a helper beside its declared function is a finding.
  That is the brief's wording. If Bob meant only "defines a function of its name", the first finding narrows to
  that. This is reversible until built.
- **Rules lane has no part:** Orc-Tao picked rules as the one lane. The reading is an engines adapter mode, and the
  rule lives in the project's rule file, so the lane that builds it is engines.
- **Covers nothing with no declarations** (engines #8280): with none, a repository's own rule checks nothing,
  which is what "covers nothing" already says for an own rule (exit 6), rather than reading clean. The first text
  said "not applicable", which the report gives only to set-aside, baseline-set and no-file-under-paths rules
  (`out_of_play`). That would have needed a report change while every other lane is stopped.
- **Which split names a file** (Coord-rules #8344 and #8381, 2026-12-17, the designer while Bob was away): the
  capture moved into `rules::glob_capture` (Kong's FIX-FORWARD: one glob dialect, the rule file's). When a wildcard
  shares `<name>`'s path component, `<name>` begins as late as the path allows and then takes the most. That is the
  split engines' regex already gave, so the move changes no finding. A glob that holds `<name>` twice, or holds it
  only in a bracket expression or after a backslash, captures nothing. Ting binds `host.X` to any file its glob
  matches with `<name>` set to `X`, so a glob such as `test_*<name>.py` could name a file Ting binds and Tao judges
  under another name. No declared glob does that today; it is listed for Bob.
