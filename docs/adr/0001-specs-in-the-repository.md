# 0001. The spec lives in the repository

- Date: 2026-11-28
- Decided by: Bob (through creator)
- Spec change: the package specs (`SPEC-*.md`) move from the designer's private ledger into `docs/spec/`, with
  these records in `docs/adr/`. Their text is unchanged by the move.
- Why: everyone builds from the same committed text. A spec kept outside the repository could not be read by every
  lane, nor reviewed with the change it governs. Decisions are no longer kept as numbered rulings; each one changes
  the spec and leaves one record here of why and when.
