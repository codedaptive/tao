# 0040. Tokens saved are measured against the engines limited to the rules

- Date: 2026-12-11. Accepted, built after the stop on new work lifts.
- Decided by: Bob, 2026-12-11, through creator #7701 (question tao-savings-baseline, from creator #7661 item 1):
  "tokens saved are measured against the same engines limited to the same rules the agent would have run (and a
  shared engine run counted once), not their raw default output". How the limited output is counted is the
  designer's call.
- Spec change: SPEC-savings, The numbers ("B counts what the engine limited to the rules would print") and
  WO-engines-savings' tests. For an engine cctao limits by its own flag, a run's whole output counts, as before. For
  an engine that runs more than its rules check, only the output records that answer one of the run's rules count,
  plus stderr.

## Why
- An outside agent measured one check at about 4.19M tokens saved (99%): markdownlint's whole raw output, 5.27M
  characters, was counted once per rule. Against the linters limited to the same rules, cctao's output was about
  10% larger. The figure claimed a saving no agent would have had.
- An agent that runs the linter itself runs it on the rules it cares about. What it would read is the records about
  those rules, so those are the baseline.
- cctao already reads each record to match it to a rule, so it can count the matched ones without running anything
  again or parsing anything new.
- The figure may now be near 0, or 0. That is the honest answer, and the line is off by default.
