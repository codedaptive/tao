# 0119. The golangci-lint default is what the engine does

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#15489, from the real-engine probes of
  golangci-lint 2.16.0 in engines-tao4-silencers part A; Kong asked for the ADR). The pick is taken.
- Spec change: SPEC-engines-common, the golangci-lint bullet. The default that ADR 0115's line is drawn against is
  what the tested golangci-lint does with the key unset. It is read from the schema, else from the linter's
  documentation, and where a real run of that version shows otherwise, the run wins.

## What changes
- The probes found the schema wrong on two keys: gomoddirectives' `replace-local` (schema true, engine false) and
  gomodguard's `blocked.local-replace-directives`. The code follows the engine, so a written `replace-local: true`
  leaves out findings the default reports and is refused.
- The probes also found how two settings really behave, and the code follows them under the same line:
  - Any revive setting written with a non-zero value turns all of revive's rules off unless
    `enable-default-rules` or `enable-all-rules` is true. Such a block leaves out every rule and is refused, naming
    the first key written.
  - staticcheck's `checks: []` and `checks: ""` run no checks and are refused (ADR 0117). A null keeps the default for
    every key and is never refused.

## Why
- **The line is about findings** (ADR 0115): what a written value leaves out compared with what the linter reports
  with the key unset. Only a run shows what it reports. A schema that says otherwise would let a silencing value
  through, or refuse a harmless one.

## Not chosen
- **The schema wins:** it is generated text and can be wrong, as these two keys show.
