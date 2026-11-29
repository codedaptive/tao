# 0007. A rule's config is refused where its engine takes none

- Date: 2026-11-28
- Decided by: the designer, on a question from the engines lane through the orchestrator
- Spec change: `SPEC-engines.md`, the `config` line: a rule that sets `config` for an engine that takes none is
  Failed before running, with a why naming the engine and the rule. `SPEC-savings.md`, "The files a run reads join
  its key": the ShellCheck item keys the scripts ShellCheck is handed and nothing it sources, since cctao runs it
  without `-x`.
- Why: eight engines ignored a rule's `config` and said nothing, so a user who set one believed it applied. A param
  an engine does not take already fails the rule, and `config` is treated the same way. The ShellCheck clause named
  a set of files that is always empty without `-x`.
