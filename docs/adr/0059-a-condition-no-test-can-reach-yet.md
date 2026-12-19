# 0059. A condition no test can reach yet keeps its line, marked

- Date: 2026-12-17
- Decided by: the designer while Bob was away. It takes Coord-procio's pick from wave 1 (#8626).
- Spec change: SPEC-layers, "Conditions". A condition that can only be reached through a seam the code lacks keeps
  its line in CONDITIONS.md, marked `(no test: refactor candidate, <the seam it needs>)`. The seam and its test are
  owed before the clean-up ends, and the mark comes off when they land.

## Why
- Some conditions cannot be reached by any test today. Examples are procio's Windows job create, assign and terminate
  failures, which SPEC-procio promises end as Spawn; run_with's wait and pipe-thread failures; and host's non-link
  reparse branch and write_new's partial-write cleanup. Reaching them needs a failure injected where the code has no
  seam.
- SPEC-layers said each line names its test, so these conditions had no line at all, and the list undercounted what
  the code must meet. With the mark, they are recorded where the conditions live, and the mark shows what is still
  owed.
- A condition only a missing seam can reach is a hard test, which house rule 8 calls a refactor candidate. Bob's brief
  ends each wave with its refactor candidates gone. The mark records the debt and does not excuse it: a crate's wave
  can land with marks, and the seams come in a follow-up order in the same lane before the clean-up ends.
