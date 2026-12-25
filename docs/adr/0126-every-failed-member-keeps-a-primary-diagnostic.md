# 0126. Every failed member keeps a primary diagnostic

- Date: 2026-12-24
- Decided by: the designer while Bob was away.
  - The requirement is creator's (#16187 and #16188, after asking Dan's land lane): every failed member keeps at
    least one primary diagnostic, even past 18. Land prints the text.
  - The design is Orc's (#16190). Director-Tao raised both caps (#16189).
  - Before this ADR was published, a draft of it added structured per-member fields to `--json`. That draft was
    replaced once creator said Land prints the text, so the fields would not reach what Land shows.
  - Building waits on creator's go.
- Spec change:
  - SPEC-rules, WO-rules-7: `Failed` gains `errors: Vec<String>`.
  - SPEC-engines: the failed-clippy-build bullet puts the error lines in `errors` and always writes each failed
    member's first one.
  - SPEC-report: `stderr_tail` is the last 20 lines of `stderr`, then every line of `errors`.

## What changes
- **Two caps left members out under ADR 0124:**
  - in engines, the `+N more` line after 18 lines swallowed the 19th member's first line;
  - in the report, the 20-line tail of the Failed text dropped the earliest members whatever engines wrote.
- **Engines' cap now spares each member's first line.** Every failed member's first error line is always written.
  The members' other lines then fill up to 18 lines in member order, and `+N more` counts the rest.
- **The report keeps the error lines whole.** The lines travel in `Failed.errors`, apart from `stderr`, so the
  report can tell them from the engine's text without parsing it. `stderr_tail` is the last 20 lines of `stderr`,
  then every `errors` line. `errors` holds at most 18 lines or one per failed member, whichever is more, plus the
  `+N more` line.
- **The `--json` shape does not change:** `stderr_tail` is still one string, and the plain output prints it as
  before.

## Why
- Land prints the text (creator #16187), so the text is where every member must be.
- A field apart from `stderr` is what lets the report keep those lines without guessing where they start in an
  engine's free text.
- Its length is bounded by the workspace's members, and every other engine's tail is unchanged.

## Not chosen
- **Structured `diagnostics` objects in `--json`** (Orc's option B, and this ADR's own unpublished draft): Land
  does not read fields, so they would not reach what Land shows. If a program later needs the fields as data, that
  is a decision with its own ADR.
- **The report finding the first diagnostic line in the text:** that means parsing an engine's text in the report,
  where a field says it plainly.
- **Raising the 20-line tail for every engine:** it would lengthen every failure's text, and it would still be a
  limit.
