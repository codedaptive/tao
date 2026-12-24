# 0103. A wrong-typed ruff settings key makes the file one that does not parse

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4. engines' controls sort found it (A5), and Orc
  sent it for a rating (#15072 item 4).
- Spec change: SPEC-engine-settings, The extend chain, gains a line: a key cctao reads whose value is not of the
  type ruff takes makes that file one that does not parse, with the why naming the file and the key.

## What changes
- cctao dropped a ruff key whose value had the wrong type, and read the rest of the file.
- A probe on ruff 0.17.8 shows that ruff refuses the whole file for `select = "E"`, `extend-select = "F"` or
  `ignore = "E501"`, with `invalid type: string ..., expected a sequence` and exit 2.
- Such a file now counts as one that does not parse, so cctao reads the chain as ruff does.

## Why
- cctao merges and counts the settings ruff runs (ADR 0091). Dropping a key ruff refuses would merge and count
  settings that ruff never runs.
- Rated severity 3, a mismatch in what cctao reads. That rests on the merged run's shape: ruff gets the settings file
  itself, or a copy with only the silencer keys taken out. A wrong-typed selector therefore reaches ruff, which fails
  the run, and a wrong-typed silencer that is taken out turns nothing off. engines confirms that shape in the order
  that builds this.

## Not chosen
- **Keeping the drop:** cctao would report on settings ruff refuses.
