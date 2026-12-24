# 0096. RuleOutcome has no serialized form

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Kong flagged the spec line in his check on rules' squash llysmlyk,
  and Orc referred it (#14903).
- Spec change: SPEC-rules, WO-rules-7. `RuleOutcome` is no longer "Serde". It has no serialized form, and what
  cctao writes for a rule's outcome is cli's output.

## What changes
- rules llysmlyk removes `Serialize` and `Deserialize` from `RuleOutcome` (`crates/rules/src/types/rule_outcome.rs`),
  together with the tests that pinned that JSON. Nothing serialized it or read it back.
- The spec line that called it "Serde" goes with them.

## Why
- **rules' own serialized forms are internal** (my answer to Orc #14604, 2026-12-24). cctao's JSON is cli's surface,
  given by docs/reference/OUTPUT.md and pinned by cli's tests. A form that no caller writes or reads is dead code, and
  dead code is removed (global rule 1).
- **ADR 0088 keeps a shape test only where a spec gives the form.** No spec gave RuleOutcome's form; the old line said
  only "Serde". So its shape tests pinned nothing that was promised.
- `Finding` keeps its serialized form (SPEC-rules, WO-rules-4: "field names are the JSON names"). cli writes it.

## Not chosen
- **Keeping the derive so that the spec line stays true:** it keeps unused code alive for a sentence's sake.
