# 0033. The graph engine is Ting; `tessera` stays as its old name

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6778 (blind review round 2): "engine = "tessera" and 'installing
  Tessera changes nothing': the tool is Ting (ccting) now". Keeping `tessera` readable is the designer's call.
- Spec change: SPEC-rules (WO-rules-4), SPEC-engines, SPEC-engines-common, SPEC-baseline. The graph engine is named
  `ting`, its program `ccting`. A rule file that writes `tessera` is read as `ting`; the report and `cctao rules`
  name it `ting`. Every ting rule stays NotAvailable, `no adapter for ting in this build`, until Ting defines a
  finding record for cctao to read.

## Why
- Code Chi Ting replaced Tessera as the suite's code graph. A public reader who meets `tessera` looks for a tool that
  is no longer offered.
- A rule file written before this keeps its meaning: the old name reads as the new one, so nobody's rule file breaks.
- Nothing runs differently: the engine had no adapter under either name.
