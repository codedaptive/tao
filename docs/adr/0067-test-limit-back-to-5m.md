# 0067. Jin's test limit is back to 5 minutes

- Date: 2026-12-20
- Kind: ADR. It retires WAR-0067 (the 15-minute limit), which this file replaces.
- Decided by: Orc-Tao, on the plan WAR-0067 set out (proposed #9885, numbered by the designer #9888, approved
  tentatively by Director-Tao #9889). The designer asked for it once cli's fix was on develop (#10233).

## What changed
- `jin.toml` `[limits] test` goes from `"15m"` back to `"5m"`.

## Why
- WAR-0067 raised the limit because Jin stopped
  `crates/cli/tests/validation/baseline_test_cmd.rs::baseline_test_on_the_built_binary` at 300 s: the test ran
  every ready baseline set twice (slow#1), and cli's fix could not land first.
- cli's fix is on develop at 2002b240 (squash vtounklq, `--fixes slow#1`): both runs in `baseline_test_cmd.rs` name
  one small ready set with `--set`, and `done_10_baseline_test.rs` stays the one test that runs every ready set.
- In the G7 that published 2002b240 the test took 16.95 s (result 18f2f43dc04d8368-bd5a-498, Nagatha #10242), well
  inside 5 minutes.
- The limit stays written in `jin.toml` rather than removed: Jin's own default is 30 s, and engines' phpstan test
  runs about 30-51 s.

## Files
- `jin.toml`
