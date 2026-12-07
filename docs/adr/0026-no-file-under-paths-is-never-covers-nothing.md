# 0026. A rule with no file under the paths given is never "covers nothing"

- Date: 2026-12-07
- Decided by: the designer, writing down what report squash vqyrrllm (narrow no-file why, reviewed with Kong) built
  to SPEC-engines' "No file under the paths"; asked by Orc-Tao #5939.
- Spec change:
  - `SPEC-report.md`, the covers-nothing list: a rule whose why is "no file of the rule under the paths given", own
    or baseline, is listed under `not_applicable` with that why and does not count toward exit 6.
  - `SPEC-engines.md`, No file under the paths: the report line added.
  - `SPEC-baseline.md`, Which outcome wins: the no-file step names the under-the-paths case, so it no longer reads
    against the paragraph below it.

## Why
- SPEC-engines already said such a rule is never covers nothing and never exit 6, since the rule file is not at
  fault; SPEC-report's exit 6 line and SPEC-baseline's order did not say so, and the baseline order contradicted
  its own next paragraph. This makes the three agree; nothing new is decided.
