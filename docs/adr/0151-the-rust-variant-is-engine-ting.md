# 0151. The Rust variant is Engine::Ting

- Date: 2026-12-28
- Decided by: Bob through creator (#19000): old product names come out of active internal paths, "and matching active
  identifiers and references". Relayed by Director-Tao (#19010); applied by the designer (decision
  tao engine-tessera-variant).
- Spec change: SPEC-rules WO-rules-4. The Rust variant for the graph engine is `Engine::Ting`, not `Engine::Tessera`.

## What changes
- The variant `Engine::Tessera` is renamed to `Engine::Ting` in rules, and in every engines, report and cli site that
  names it.

## What does not change
- The rule file names the engine `ting`, and `tessera` stays an unknown engine (ADR 0113).
- Lint behavior, historical records and the negative tests that check `tessera` is refused.

## Why
- **Bob's request covers it.** The variant is an active identifier that still carries the old name.
- ADR 0113 kept the name only because renaming it was not part of that decision. This decision makes it part.

## Not chosen
- **Keeping `Engine::Tessera` as an alias.** That would be a bridge, and Code Chi keeps no backward compatibility
  (ADR 0113).
