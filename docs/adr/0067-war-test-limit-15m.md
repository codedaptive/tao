# 0067. WAR: Jin's test limit is 15 minutes

- Date: 2026-12-19
- Kind: WAR (workaround). ADR-0067 retires it.
- Decided by: Orc-Tao proposed it (#9885) and the designer numbered it (#9888). Director-Tao approved it
  tentatively for Bob's review (#9889), because it clears a hard block.

## What it works around, and why
- `jin.toml` `[limits] test` was `"5m"`. With that limit, Jin stopped
  `crates/cli/tests/validation/baseline_test_cmd.rs::baseline_test_on_the_built_binary` at 300 s
  (`run_clean.rs:16`) in G7 at e785fd20 (Nagatha #9884). The test runs every ready baseline set twice, once as
  `--json` and once as text (slow#1).
- The proper fix is a cli change, and cli cannot join anything until report's squash sqkyupuv is published
  (Coord-cli #9856). sqkyupuv is in the batch this G7 blocks, so the fix cannot land first.
- This WAR raises the limit to `"15m"`. It skips no test and passes nothing by hand: G7 still runs every test
  through Jin.

## What could go wrong while it is in
- A test that hangs holds G7 for 15 minutes instead of 5.

## The proper fix, and its owner
- Owner: the cli lane (Orc #9880). In `baseline_test_cmd.rs`, both runs (`--json` and text) name one small ready
  set with `--set`. `done_10_baseline_test.rs` stays the one test that runs every ready set.
- When that lands, ADR-0067 puts `[limits] test` back to `"5m"` and retires this WAR.

## Files
- `jin.toml`
