# 0104. ast-grep's sgconfig is read following no link

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's pick (#15108), from engines' preflight for its links order.
- Spec change: SPEC-engines, "ast-grep loads no native code from the repository", says the sgconfig is read through
  `Files::read_single_link`. SPEC-engines-common, "Links in what cctao reads from the repository", takes the
  sgconfig off its list of vetted files and names it as the one stricter read.

## What changes
- ADR 0098 listed ast-grep's sgconfig as a file cctao vets, so it would follow links where ast-grep does. But cctao
  has read it through `read_single_link` since ADR 0093 (`sgconfig_refusal.rs:10`): it follows no link, and takes
  only a regular file with a single hard link.
- That stays, and the spec now says so. A link, a hard-linked file or anything else there is an sgconfig cctao
  cannot read, so every ast-grep rule is refused. No code change.

## Why
- It is stricter than the rule for vetted files, and safe. Where cctao cannot vet the sgconfig it runs no ast-grep
  rule, so it never vets a file other than the one ast-grep reads.

## Not chosen
- **Following links as ast-grep does:** it loosens an ADR 0093 control for no gain.
