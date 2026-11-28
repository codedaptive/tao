# 0002. Globs are literal outside glob syntax

- Date: 2026-11-28
- Decided by: Bob (mission additions from the Gortex review)
- Spec change: `SPEC-rules.md`, WO-rules-2, the line "Globs are literal outside glob syntax".
- Why: in another tool's gitignore-style matcher a trailing `$` excluded every path and an unbalanced `[` dropped a
  rule with no word. A rule file must never lose a rule or its whole scope to one character, so such a character
  matches itself, and a glob that cannot compile is a rule-file problem the user sees.
