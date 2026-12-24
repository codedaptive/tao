# 0105. `--json` output escapes DEL and the C1 controls

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-cli's pick (#15104, cli-tao4-control-escape), in milestone
  tao 4.
- Spec change: SPEC-cli WO-cli-2, "Control characters are shown escaped, every command": `--json` does not go
  through the text escape, and writes U+007F and U+0080 to U+009F as JSON's `\u007f` to `\u009f` escapes. The test
  line checks `--json` for raw bytes.

## What changes
- ADR 0099 said JSON already escapes control characters, so `--json` needed nothing. That was wrong: serde_json
  1.0.157 escapes only U+0000 to U+001F, the quote and the backslash (`src/ser.rs:2147-2160`). DEL and the C1
  controls reached `--json` on stdout raw, U+009B included.
- The text escape cannot run over `--json`, because `\u{9b}` is not JSON.
- So `--json` writes U+007F and U+0080 to U+009F as JSON's own escapes.

## Why
- A JSON reader gets the same string, so the machine surface stays exact. Only the bytes of those characters change.
- ADR 0099 includes C1 because some terminals act on U+009B by itself. `--json` reaches the same terminal.

## Not chosen
- **Leaving `--json` as serde_json writes it:** it would keep a raw U+009B on the terminal.
