# 0094. A gitleaks config cctao cannot read fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Orc referred engines' finding oqzykpwk#1, severity 2 security
  (#14535; Orc's moot fact 27ec5870, 'decision needed tao oqzykpwk#1'), and Director-Tao asked for it (#14645).
- Spec change: SPEC-engines gains "A gitleaks exception outside the rule file fails the rule". It states the guard
  the code already keeps: an allowlist anywhere in the config's extend chain, a chain member that does not parse,
  and a `.gitleaksignore` that lists a finding. It adds one case: a chain member that is there but cannot be read
  as text.

## What changes
- `extend_chain.rs:18` skipped a chain member it could not read, and never followed that member's own extends. An
  allowlist in that member, or behind it, went unrefused, so gitleaks could drop findings the rule file never
  excused.
- Such a member now fails the rule before gitleaks runs, naming the file and the read error, as a member that does
  not parse already does.
- The guard had no spec text, only code. It is written down now so the case has a line to be built against.

## Why
- **The rule file is the only home for an exception** (product rules). The guard exists to keep a gitleaks
  allowlist from being one.
- **What cctao cannot read, it cannot vet.** The guard already treats a config that does not parse this way, and
  ADR 0093 treats an sgconfig cctao cannot read the same.
- **Failed, not not available:** gitleaks is there. The run could not be made as the rule file asks.
- **A config that is not there is not refused.** It declares no allowlist. Whether gitleaks fails on a missing
  extend is gitleaks' own answer, and a run that fails is Failed in any case.

## Not chosen
- **Skipping the member (the code as it was):** it is the hole.
- **Running gitleaks and reading its findings anyway:** it reports a list gitleaks may have cut by a hidden
  allowlist, so it can read clean while a secret is there.
