# 0045. A rule has its own availability

- Date: 2026-12-12
- Decided by: the designer, from Coord-engines #8003. ADR 0041 made some flag-and-feature rows apply to one rule:
  a code's oldest release, a param's flag, a config feature. `availability_in` takes an engine and a folder, so it
  cannot apply those rows. ShellCheck 0.7.2 with an SC2286 rule showed the gap: `cctao check` gave NotAvailable,
  while `cctao rules` gave Available. The spec's "One answer everywhere" says they agree.
- Spec change: SPEC-engines adds `rule_availability_in(rule: &Rule, folder: &Path) -> Availability`, and
  `availability_in` now judges the engine alone. SPEC-engines-common, "One answer everywhere", says which call
  gives which verdict, and the per-code entry names `rule_availability_in`.

## Why
- A verdict that depends on the rule needs the rule. `Rule` carries its engine, its check, its params and its
  config, so the rule and the folder are enough.
- The report's engines line is one line per engine. An engine is still worth running when one of its rules needs a
  newer release, so that line keeps the engine-wide rows. The rule that cannot run says so on its own line.
- `cctao rules` and `cctao baseline test` show a verdict per rule, so they take the rule's verdict, the one `cctao
  check` gives.
