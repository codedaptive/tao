# 0046. Corrections to the savings count and to a rule's availability

- Date: 2026-12-12
- Decided by: the designer, from questions the lanes asked while building ADRs 0040 and 0045: engines #8031
  (fd151e38), engines #8044 (31ceb6bb) and Coord-cli #8072 (956be9b7). Each takes the lane's pick. None
  changes what Bob decided in ADR 0040.
- Spec change:
  - SPEC-savings, The numbers: clippy moves from the engines limited by their own flag to the engines that run
    more than the rules check. A runs-more count stops at the first record cctao cannot read: that record and
    every one after it count 0.
  - SPEC-engines, `rule_availability_in`: it judges whether the installed engine can run the rule, with the `why`
    `run_rules` gives when it cannot. A param the engine refuses, the rule's files and the run's base stay with the
    run. Only `cctao rules` asks it; `cctao baseline test` takes the verdict from its own run.
  - SPEC-engine-settings: when the rule file's folder does not resolve, `cctao rules` lists no `ruff-project`
    rule.

## Why
- clippy: `--warn=<lint>` adds the rule's lint to clippy's default lints; it does not limit the run to it. cctao
  picks the rule's answers out by lint code, so clippy is an engine that runs more than the rules check (ADR 0040).
- An unreadable record: no rule can read it, so it answers none, and after it the records cannot be told apart.
  Counting them 0 can only lower B, never inflate the savings. The spec already leaves out runs that would inflate
  them.
- The run's base: without `--base` an `only_with_base` rule is not applicable, which is not the same as not
  available (SPEC-baseline, `only_with_base`). `cctao rules` takes no base and leaves such a rule out on purpose
  (SPEC-cli, WO-cli-rules-not-applicable). ADR 0045's "the verdict `run_rules` gives before the rule runs" claimed
  more than a call with no base argument can judge.
- `cctao baseline test` runs each rule's cases, so its run already gives the per-rule verdict. Asking
  `rule_availability_in` too would probe twice for one answer.
- `ruff-project` is listed only when the project has selectors. With a folder that does not resolve, the selectors
  cannot be read. The listing still says why, since every rule's engine there is NotAvailable naming the folder.
