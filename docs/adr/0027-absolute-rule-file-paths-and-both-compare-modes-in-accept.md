# 0027. An absolute path inside the repository is read; accept runs both compare modes

- Date: 2026-12-07
- Decided by: the designer, on Orc-Tao #5983 (cli squash syzrvnkq, with Kong). Bob is away; for his review.
- Spec change:
  - `SPEC-cli.md`, `cctao rules --loosened`: an absolute path to a rule's `check` or `config` that lies inside the
    repository is accepted, made relative to the rule file's folder and read as that path at the base and now. Only
    a file outside the repository is exit 2.
  - `SPEC-accept.md`: Done 2 runs as two cases, plain `--base` and `--base --added-lines`.
  - `SPEC-baseline.md`, Which outcome wins: rewrapped to the page width (Kong #5968); no wording change.

## Why
- The exit 2 exists because a file outside the repository has no copy in git at the base. A file inside it has one,
  whatever form its path takes, so refusing it would refuse a question cctao can answer.
- Done 2 is "new violations only"; the plain `--base` compare is the default mode and the only one that runs the
  engines on the base. Once Done 2 moved to `--added-lines`, nothing in `make accept` ran it.
