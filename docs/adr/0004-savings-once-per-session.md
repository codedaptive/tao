# 0004. An engine run counts once per session

- Date: 2026-11-28
- Decided by: Bob, choosing the designer's recommendation
- Spec change: `SPEC-savings.md`, section "Once per session": a run keyed by rule, engine and its files' contents
  counts once in a session; no file cap.
- Why: the count was meant to follow the way the Gortex review counts savings (each file once per session, at most
  eight files a call). That way counts files a tool saved an agent from reading. cctao's baseline is already only
  the checked files' engine output, and engines do not split their output by file. So the honest equivalent is not
  to count the same run twice, and a cap on files has nothing to apply to.
