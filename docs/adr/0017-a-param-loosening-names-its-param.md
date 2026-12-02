# 0017. A param loosening names its param

- Date: 2026-12-02
- Decided by: the designer, on Orc's question (#5121) from rules squash uroptoty, where the code and the spec
  disagreed. Bob is away; it is for his review.
- Spec change: `SPEC-baseline.md`, What a change loosened. For `threshold_raised` and `params_changed`, `before`
  and `after` now hold `key = value`, with the value as TOML writes it inline (`max_lines = 100`,
  `style = "strict"`), not the bare value. A side where the key is absent is left out. This is how rules built it.
- The text first went in as an amendment to ADR 0012 (develop 8db4bb4). Nagatha's lkpmqvkk#1 moved it here: a new
  decision gets its own ADR.

## Why
- **The entry has no other field that names the param.** A loosening has `kind`, `about` (the rule id), `before` and
  `after`. With bare values, a rule with two thresholds, or any `params_changed`, would not say which param moved.
- **The promise is every weakening listed so that a reader can act on it** (ADR 0012). A value with no name does not
  meet it.

## Not chosen
- **A `key` field.** It adds a field to the JSON to say what the string already says, and rules would build it again
  for nothing.
