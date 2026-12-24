# 0113. The rule file has no tessera alias

- Date: 2026-12-24
- Decided by: Bob's standing decision through creator (#15289, relayed by Orc-Tao #15291): Code Chi has no
  backward-compatibility requirement for now, so no legacy alias is kept, and spec lines that exist only to keep an
  earlier version working go. The designer applied it while Bob was away.
- Spec change: SPEC-rules WO-rules-4. The rule file names the graph engine `ting` only. `tessera` is no longer read
  as `ting`; it is an unknown engine, as any other name is.

## What changes
- `engine = "tessera"` was read as Ting, the name kept from before the engine was renamed. No set and no rule file in
  Tao, and none in the team's lanes, writes it.
- The Rust variant keeps its name, `Engine::Tessera`. That is code layout, not compatibility.

## Why
- **The alias kept only an earlier rule file working.** Bob's decision drops exactly that.
- **Nothing reads it.** No caller has to move.

## Not chosen
- **Dropping the frozen set versions as well.** A released set version stays frozen and carried (SPEC-baseline). That
  is not compatibility with an earlier cctao: a repository's rules change only when its rule file does (product.md:
  the rule file is the only home for a rule). A set changed in place would change a repository's rules without its
  rule file changing.
- **Renaming `Engine::Tessera` now.** It is not compatibility, and it is no part of this decision.
