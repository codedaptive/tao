# 0060. The comment rules are warnings in standard@4 and comments@3

- Date: 2026-12-18
- Decided by: Bob, house rule 3 (2026-12-18, METHOD-no-false-stops-2026-12-18.md, rule 5): "Rules about form (level
  lines, comment rules) warn and count; they never refuse." Sent as required by creator #8805 and Orc-Tao #8807.
  Which rules count as form, and which set versions carry the change, was the designer's call.
- Spec change: SPEC-baseline, new section "standard@4 and comments@3: rules about form warn". standard@4's and
  comments@3's ten comment rules (`tm-change-adds-comment-*` and `tm-change-adds-doc-comment-*`) are
  `severity = "warning"`. No other rule changes severity. standard@3 and comments@2 stay as published.

## Why
- An error finding fails `cctao check`, and a failing check stops a landing. Under house rule 3 only a failing test
  or build may stop work. A comment is a matter of form, so its rule warns and counts.
- The change first went into standard@3 and comments@2, then unreleased. On Bob's "act now" (creator #8847) they
  were published and installed on 2026-12-18 with the fast fix 3a46e630, at `error`, before the change joined them.
  Teams now run them, so their results may move only when their rule files move (SPEC-baseline, What the baseline
  is): the change goes into the next versions (Orc-Tao #8850). The Backporter not having released them yet does not
  matter; what is installed and run is what is frozen.
- Only the comment rules are about form. standard@1's rules are all warnings already. The house sets' errors judge a
  design (a stored Bool, a fake of the team's own kit), so they are not form rules and keep their severity.
