# 0072. A rule names the library and sample to use

- Date: 2026-12-21
- Decided by: Bob, 2026-12-21, through Director-Tao #11148, answering question tao-rule-library-keys: approved as
  proposed (the designer's note of 2026-12-21, from Orc's suggestion on creator #11077).
- Spec change:
  - SPEC-rules: optional rule keys `library` (the house library to use instead) and `sample` (where to see it used:
    a repository path or a URL), on any rule; `Finding` gains both, null when unset.
  - SPEC-baseline: an `[[override]]` may set `library` and `sample` on a set rule; `--loosened` never lists them.
  - SPEC-report: the text form prints `use: <library>[; see <sample>]` or `see: <sample>` after the fix; the
    stored record leaves them out, as it leaves out the fix.

## What a user sees
A finding can point at the code to use instead. For example, a repository sets `library` and `sample` on
`tm-paths-hardcoded-rust` in its override, and each hardcoded path the rule finds prints the fix, then
`use: <library>; see <sample>`. In JSON the finding carries both.

## Why
- `fix` says what to do but cannot name the house code that does it in a form an agent or a report can read.
- A set cannot know a repository's house libraries, so the override is where most will be set.
- They change no finding, so changing them loosens nothing.

## Not chosen
- **The library in `fix` text:** works today, but nothing can read the name out of a sentence.
- **One `instead` table:** a level of nesting for two strings, with nothing gained.
- **Checking that `sample` exists:** a rule reports; it never refuses.
