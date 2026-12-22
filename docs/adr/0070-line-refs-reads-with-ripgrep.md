# 0070. line_refs reads with ripgrep

- Date: 2026-12-21
- Decided by: Bob, 2026-12-21, through Director-Tao #11142, answering question tao-line-refs-reader-2 (Kong's
  finding twnkpxxy#1): line_refs is cctao searching file text, and it can use rg, or Ting's grep where installed if
  that fits; Ting is not required. The designer picked rg alone (below).
- Spec change (SPEC-text-and-change-rules, WO-engines-line-refs):
  - Who reads: git lists the files through ccvcslib, as before. `rg` now searches the rule's files for the
    reference pattern and counts the named files' lines; cctao only judges. This replaces ADR 0049's "cctao reads
    each file" and its 8000-byte binary rule, which becomes rg's.
  - When it does not run: where a ripgrep rule would be not available, line_refs is too. The rule's `engine` stays
    `git`.
  - A worked example of a reference and its finding.

## What a user sees
The same findings as before, at the same lines, with the same whys. A file rg reads as binary is not searched,
where before only a NUL in the first 8000 bytes counted. A machine without `rg` now gets line_refs as not
available, never clean.

## Why
- The mission says an engine does the reading (What 2: "Rules, not parsers. Every rule names an engine that does
  the reading"). ADR 0049 had cctao read the text itself, which Kong filed as a breach (twnkpxxy#1).
- rg is already one of Tao's engines (WO-engines-ripgrep), with its tested versions, its JSON reader and its
  not-available case, so line_refs adds no new program.
- Matching stays a match, not a parse: the pattern is the spec's fixed `<path>:<N>` shape.

## Not chosen
- **Ting's grep where installed:** Bob allowed it but did not require it. Tao must work without Ting (useful
  alone), so rg would still be needed beside it, and two readers could give two answers on two machines.
- **git grep through ccvcslib:** ccvcslib has no grep, and adding one would put this check on another team's
  release.
- **Keeping ADR 0049 as built:** it leaves the mission's line broken.
