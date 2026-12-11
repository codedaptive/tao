# 0036. The counts line's nouns agree with their counts

- Date: 2026-12-11
- Decided by: Bob, 2026-12-11, through creator #7220 item 5 and Orc #7229: fix "1 findings" in the code, not only in
  the README sample. Taking `error`, `warning` and `exception` along with `finding` is the designer's call.
- Spec change: SPEC-report (render_text, the counts line). `finding`, `error`, `warning` and `exception` are singular
  at a count of 1 and plural otherwise, 0 included. The other words, the order and the JSON keys are unchanged.

## Why
- Outside readers quoted "1 findings" from the README sample as careless. The sample is printed by the code, so the
  code is what changes.
- "0 warning" and "2 error" are the same fault as "1 findings"; fixing one noun and leaving the others would put the
  fault right back in the next sample.
- The JSON report is what scripts read, and it does not change.
