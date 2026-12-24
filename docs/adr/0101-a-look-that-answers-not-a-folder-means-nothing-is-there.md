# 0101. A look that answers "not a folder" means nothing is there

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#14994). This text first sat in ADR 0097 as
  a later section; it moved here because each new decision is its own ADR (Kong #15136).
- Spec change: SPEC-engines, the `.gitleaksignore` refusal and the gitleaks row of the "Narrowed by" table: a look
  that answers not found or not a folder means nothing is there.

## What changes
- A narrowed path that is a file, such as `inside.txt`, makes the look at `inside.txt/.gitleaksignore` answer not a
  folder, on both host and the fake. ADR 0097 counted every failed look as a `.gitleaksignore` that is there, so this
  answer did too.
- Now both the refusal and the narrowing row treat not found and not a folder alike.

## Why
- Nothing can be under a file.
- Counting that answer as a failed look would turn every narrowed file into a run over the whole folder, for no gain.

## Not chosen
- **The literal reading of ADR 0097:** every narrowed file would count as holding a `.gitleaksignore`, and narrowing
  gitleaks would never narrow.
