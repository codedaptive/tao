# 0095. A .gitleaksignore cctao cannot read fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Kong found it in engines' squash qpkwvkzu, severity 2 security
  (#14812), and Orc referred it (#14820).
- Spec change: SPEC-engines, "A gitleaks exception outside the rule file fails the rule", gains one case: a
  `.gitleaksignore` in the rule's folder that is a file, or a link to one, and cannot be read.

## What changes
- `suppression_why.rs:11` reads `.gitleaksignore` through `regular_text`, which gives nothing when the read fails.
  The file was then treated as listing nothing, so one that lists a finding went unrefused, and gitleaks could drop
  findings the rule file never excused.
- Such a file now fails the rule before gitleaks runs, naming the file and the read error.
- One that is not there, or that gitleaks skips (a folder, a link to one, a dangling link), still lists nothing.

## Why
- **The rule file is the only home for an exception** (product rules). The guard exists to keep `.gitleaksignore`
  from being one.
- **What cctao cannot read, it cannot vet.** ADR 0094 settled this for a gitleaks config in the extend chain, and
  ADR 0093 for an sgconfig. The ignore file is the same kind of input.
- **Failed, not not available:** gitleaks is there. The run could not be made as the rule file asks.
- **Only what gitleaks would read is refused.** The gitleaks row of SPEC-engines' WO-engines-narrow table already says which `.gitleaksignore`
  gitleaks reads: a file or a link to one. Refusing a folder gitleaks skips would fail a rule over something that
  excuses nothing.

## Not chosen
- **Treating it as empty (the code as it was):** it is the hole.
- **Running gitleaks and reading its findings anyway:** gitleaks may read the file cctao could not, so the report
  can read clean while a secret is there.
