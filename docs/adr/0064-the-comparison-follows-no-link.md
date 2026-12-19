# 0064. The comparison follows no link

- Date: 2026-12-19
- Decided by: the designer, on report's picks for wave4-report-ports (report #9319, Orc #9277), under Bob's house
  design rules 2 and 3 (2026-12-13) and milestone tao 1 (house-rule test clean-up).
- Spec change: SPEC-report, "A finding's key". The comparison (`keep_caused`) reads the head's files through
  `ports::Files` without following links:
  - a finding in a symbolic link gets empty line text, as a file that cannot be read already does;
  - a renamed file's old path is gone only when `Files` finds nothing there. A link at the old path, even one that
    points nowhere, or any other read error, leaves the path in place, so the rename is not applied.

## Why
- Through the interface, never around it (house rule 2): `Files` offers only reads that do not follow links, and
  report reaching `std::fs` to keep the old behaviour would bypass it.
- Git stores a link as the link, not its target. Reading the head without following links puts both sides of the
  comparison on the same footing. Following the link at head and reading the link at base compared two different
  things.
- When in doubt the comparison reports, never hides. A path counted as present leaves the rename out, so its
  findings count as new. Over-reporting is visible and can be excepted, while a hidden finding is not.
- Adding an `exists` and a following read to `Files` was rejected. It would widen the interface for one caller and
  bring back the base and head mismatch above.
