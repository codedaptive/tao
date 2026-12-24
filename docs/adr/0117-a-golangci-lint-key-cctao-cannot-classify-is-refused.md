# 0117. A golangci-lint key cctao cannot classify is refused

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on four choices the engines lead made in engines-tao4-silencers
  part A (Coord-engines #15410; change review PASS, Kong's request check CLEAR). All four are kept; the fourth is
  stated as the linter reads an empty list.
- Spec change: SPEC-engines-common, the golangci-lint bullet of "No silencer is honoured unseen". Three lines under
  ADR 0115's line: where a default comes from when the schema gives none, that a key cctao cannot classify is
  refused, and how an empty list reads.

## What changes
- **A default the schema does not give** is taken from the linter's documentation (staticcheck's `checks`,
  revive's `confidence` 0.8, interfacebloat's `max` 10 and others). The lead confirms each from the linter's source.
- **A key cctao cannot classify is refused.** errorlint's `allowed-errors` has no description in the schema.
  revive's `rules` would need a judgment across keys (`enable-default-rules`, each rule's `disabled`, `exclude` and
  `arguments`). Both are refused whole.
- **An empty list** that would replace a default set (`checks: []`) is read as the linter reads it. Where the linter
  takes an empty list as unset, it is the default and is not refused.

## Why
- **What cctao cannot vet, it refuses** (ADR 0093, 0094, 0095, 0097). ADR 0115's rule against over-refusing covers a
  value cctao knows leaves nothing out, such as a written default. It does not cover a key whose effect cctao cannot
  read.
- **The empty list follows ADR 0115's line.** What counts is what the linter would leave out, not how the value looks.

## Not chosen
- **Refusing only the revive rules that leave findings out:** it would need each rule's defaults and arguments
  classified. That is a later order if a repository needs it; it goes to the next review.
- **Treating every empty list as the default:** a linter that reads an empty list as no checks would then be
  silenced unseen.
