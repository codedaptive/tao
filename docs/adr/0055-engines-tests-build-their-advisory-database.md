# 0055. engines' cargo-audit tests build their own advisory database

- Date: 2026-12-17
- Decided by:
  - creator #8563 (a), on Jin's runner failures (#35456): "a test never depends on make's environment; each
    cargo_audit test sets its own advisory-db path".
  - The form is engines' pick (#8566), taken by the designer while Bob was away.
- Spec change: SPEC-platforms, "cargo-audit's advisory database, in tests".
  - engines' integration tests write a minimal advisory database, holding only the advisories their cases assert,
    in their throwaway home, and reach it through that home's `CARGO_HOME`.
  - Validation (cli's case and `make accept`) keeps reading the real database from `TAO_TEST_ADVISORY_DB`.

## Why
- engines' cargo_audit integration tests failed under Jin's runner because make's export of `TAO_TEST_ADVISORY_DB`
  was not there. A test that needs its runner's environment is not a test of the change.
- The old line said a test "cannot make" the database because it is an engine's data. But the cases assert one
  advisory, and an advisory file is data the test can write, like the files product.md has every real-engine test
  make in its throwaway repository.
- The old "no test finds the database through the home folder" guarded the real home's copy. A home the test made
  is not that, so reaching the database through its `CARGO_HOME` keeps the line's purpose.
- Validation is where the real database earns its place: it shows cctao against cargo-audit as a user runs it. So
  the variable stays there, with its failure naming it.
- Whether cargo-audit 0.23 needs the database to be a git repository is engines' to find while building. The spec
  says only "in the form cargo-audit reads".
