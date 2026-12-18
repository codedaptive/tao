# 0060. The comment rules in standard@3 and comments@2 are warnings

- Date: 2026-12-18
- Decided by: Bob, house rule 3 (2026-12-18, METHOD-no-false-stops-2026-12-18.md, rule 5): "Rules about form (level
  lines, comment rules) warn and count; they never refuse." Sent as required by creator #8805 and Orc-Tao #8807.
  Which rules count as form, and that the change goes into standard@3 and comments@2, was the designer's call.
- Spec change: SPEC-baseline, "standard@3 and comments@2: Jin's level line". standard@3's and comments@2's ten
  comment rules (`tm-change-adds-comment-*` and `tm-change-adds-doc-comment-*`) are `severity = "warning"`. No other
  rule changes severity.

## Why
- An error finding fails `cctao check`, and a failing check stops a landing. Under house rule 3 only a failing test
  or build may stop work. A comment is a matter of form, so its rule warns and counts.
- standard@3 and comments@2 are not released yet: they carry the `codechi:test` change (3a46e630), which has not
  shipped. So the change goes into them, with no new version. standard@2 and comments@1 are released and frozen, and
  they keep `error`. A repository moves one word to get both changes.
- Only the comment rules are about form. standard@1's rules are all warnings already. The house sets' errors judge a
  design (a stored Bool, a fake of the team's own kit), so they are not form rules and keep their severity.
