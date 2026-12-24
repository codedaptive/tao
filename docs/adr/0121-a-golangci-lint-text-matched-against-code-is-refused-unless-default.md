# 0121. A golangci-lint text matched against code is refused unless it is the default

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' picks (#15850, engines-tao4-silencer-default-probes,
  Orc #15499; Kong's request check finding F1). All three picks are taken.
- Spec change: SPEC-engines-common, the golangci-lint bullet. ADR 0117's line for a key cctao cannot classify now
  also names a text or pattern whose effect depends on the code it is matched against. Any value of such a key other
  than the default is refused.

## What changes
- **Kong F1.** gosec's `config.global.#nosec` and testpackage's `skip-regexp` are a tag and a regex. What they leave
  out depends on the code they meet. The lead refused every value but the default. Kong noted that some other
  values leave nothing out today (`skip-regexp: "zzz"`, `#nosec: "#zzz"`). They stay refused: cctao cannot tell what
  such a value leaves out without matching it against all the code, including code written later. wrapcheck's three
  signature and pattern lists are refused the same way.
- **Over-refused defaults.** exhaustruct_v5 `enforce-patterns`, goconst `match-constant` and protogetter
  `replace-first-arg-in-append` refused a value that leaves nothing out at the probed default. Those values are no
  longer refused, as recvcheck's `disable-builtin` was not (ADR 0115: a written default is not refused). Any other
  value of a key matched against code stays refused by this ADR.
- **No rows for keys that only add findings.** decorder, forbidigo and gochecksumtype keys either default as the
  schema says or, where they do not, only add findings. None leaves anything out, so none gets a row.

## Why
- **What cctao cannot vet, it refuses** (ADR 0093, 0117). A pattern that matches nothing today can exempt code
  tomorrow, unseen by the exception count.
- **Refusing only the probed texts leaves a hole:** any other tag or regex could exempt code.

## Not chosen
- **Refusing only values shown to leave something out (Kong's reading):** it would need every value matched against
  the code at every run, and a value would pass or fail as the code changed.
