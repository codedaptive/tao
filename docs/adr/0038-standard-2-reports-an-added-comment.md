# 0038. standard@2 reports a comment a change adds, as an error

- Date: 2026-12-11
- Decided by: Bob, 2026-12-11, through creator #7551: comments in files are deprecated; build the comment rule, one
  rule per supported language on the ast-grep engine, a comment on a line the change touches (`--base`) an error,
  with his allow list (licence headers and any header in vendored code, shebangs, tool directives, Rust `// SAFETY:`
  on unsafe blocks, `///` doc comments on public items when the repository opts in; docstrings and doc comments with
  compiled examples are not comments), shipped as a standard rule teams turn on, in the next release. The designer's
  calls: the set version, the ids, the split doc-comment rule as the opt-in, and the word lists.
- Spec change: SPEC-baseline, new section "standard@2: the comment rule"; "Later, not in M8: the comments that stay"
  becomes "The comments that stay". standard@2 is standard@1's 53 rules unchanged, then
  `tm-change-adds-comment-<language>` for Rust, Swift, Python, JavaScript, TypeScript, Go, C and C++, and
  `tm-change-adds-doc-comment-rust` and `-swift`. Each is an ast-grep error with `only_with_base = true`.

## Why
- A released set is frozen (SPEC-baseline, What the baseline is), so a new rule is a new version. Taking standard@2
  is the line in `tao.toml` that turns the rule on; a repository that stays on standard@1 sees no change, which is
  "teams turn on".
- `tm-change-adds-*` is the family for what a change adds, judged only with a base, so the name says when it fires.
  Without a base the rule is not applicable: no comment already in a repository is reported or cleaned up.
- The opt-in for doc comments on public items needs no new mechanism: those comments are found by their own rule,
  and a repository opts in by turning that rule off with an `[[override]]`, as it turns off any baseline rule.
- standard@1 is all-warning because the spec raised no stock lint; Bob raised this one, so it is an error, and
  standard@2 is no longer all-warning.
