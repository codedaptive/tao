# 0099. Control characters are shown escaped

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4. Orc's controls report rated it severity 2: cli's
  gap 7 and report's G2 (`Orc-Tao/ledger/reports/tao4-controls-report.md:51-53`). Orc's pick is taken (#14649, Orc
  04:02 (c)).
- Spec change: SPEC-cli WO-cli-2 gains "Control characters are shown escaped, every command".

## What changes
- Text from outside cctao reached the terminal raw, with no guard and no test. That text includes engine stderr,
  version words, rule-file text, finding text, rule ids and reasons, and the git author. A hostile repository or
  engine could print an escape sequence that rewrites the terminal: hiding lines, faking a clean result, or setting
  the window title.
- Every control character other than tab and line feed is now written as `\u{<hex>}`, at the one place cctao writes
  stdout and stderr.

## Why
- **One place, not each caller.** cctao's own text holds no control characters but tab and line feed. JSON already
  escapes them inside strings. So escaping at the write covers every source, those added later included, and leaves
  cctao's own text and `--json` as they are (house rule 1).
- **Tab and line feed stay.** The text form and engine stderr tails are laid out with them. A line feed in outside
  text can make a line that looks like cctao's own, but it cannot drive the terminal, and the machine surface,
  `--json`, keeps every field exact.
- **C1 controls are included** (U+0080 to U+009F). Some terminals act on U+009B as an escape sequence by itself.
- **`\u{..}` is Rust's own form**, so it reads plainly and cannot be mistaken for the character.

## Not chosen
- **Escaping per field in report and cli:** every new field would need its own guard, and one would be missed.
- **Dropping control characters:** that hides what an engine said. Escaped, the text stays readable and shows that
  something was there.
- **Bidirectional-text controls** (U+202A to U+202E, U+2066 to U+2069): they reorder what is shown but do not drive
  the terminal. They are left for a later review, if a finding asks for it.

## Settled with it
- 2026-12-24, Coord-cli #15104, the designer while Bob was away: "JSON already escapes them" was wrong.
  serde_json 1.0.157 escapes only U+0000 to U+001F, the quote and the backslash (`src/ser.rs:2147-2160`), so DEL
  and the C1 controls reached `--json` on stdout raw, U+009B included. The text escape cannot run over `--json`,
  because `\u{9b}` is not JSON. So `--json` writes U+007F and U+0080 to U+009F as JSON's own `\u007f` to `\u009f`
  escapes. A JSON reader gets the same string, so the machine surface stays exact. Not chosen: leaving `--json` as
  serde_json writes it, which would keep a raw U+009B on the terminal, the case this ADR includes C1 for.
