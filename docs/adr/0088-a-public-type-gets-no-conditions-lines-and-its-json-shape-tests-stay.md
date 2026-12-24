# 0088. A public type gets no CONDITIONS lines, and its JSON shape tests stay

- Date: 2026-12-23
- Decided by: the designer while Bob was away. It writes down Orc-Tao's choice for report's test audit (#13777;
  order tao3-report-gaps), so every lane auditing in milestone tao 3 does the same.
- Spec change: SPEC-layers, Conditions, gains one bullet:
  - A public type gets no CONDITIONS lines.
  - A test that pins a serialized form a spec gives checks that spec's promise, so it is kept.
  - Only the crate that owns the type pins its form. Another crate pins only what it adds.

## Why
- **Conditions name functions.** The section lists "each public function", and a type with no function of its own
  has no inputs, boundaries or errors to list.
- **Read literally, "a test that checks no condition is deleted" would delete the shape tests.** Those tests are what
  hold a JSON shape that a spec promises, such as SPEC-report's report keys or SPEC-baseline's new fields, to that
  spec. Deleting them would leave a published shape untested.
- **One owner per shape.** report-silenced-pin (Orc-Tao, 2026-12-22) removed report's copy of Finding's JSON because
  it re-proved rules' level and broke on every new Finding field (house rule 5). The bullet keeps that the rule.

## Not chosen
- **A CONDITIONS line for each field of each type:** that makes the lists longer and says nothing the shape test
  and the spec do not already say.
