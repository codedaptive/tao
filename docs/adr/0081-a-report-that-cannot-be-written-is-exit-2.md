# 0081. A report that cannot be written is exit 2

- Date: 2026-12-22
- Decided by: the orchestrator (Orc #12866, on engines #12863), recorded by the designer. No document said what
  `cctao check` does when its report cannot be written.
- Spec change:
  - SPEC-cli WO-cli-2: the exit-2 row adds "the report cannot be written".
  - SPEC-cli WO-cli-3: a new item, "A report that cannot be written".
  - SPEC-cli WO-cli-5: the exit-2 list adds the same case.

## Why
- **What happened:** `write_check_json` and `write_check_text` dropped the write's error
  (`let _ = writeln!(out, ...)`, `crates/cli/src/app/write_check_json.rs:16`). A check whose stdout hit a full disk
  or a closed pipe exited with the report's code on an empty stdout. That broke Moot's tool-check on omega
  (engines #12863).
- **"Not available" is never "clean"** (product rules). A report that reached no one is not an answer, so its code
  must not stand for one. Exit 2 is cctao's code for "no answer, here is why". It heads WO-cli-2's order, so it wins
  over the report's code.
- **The flush counts.** Text buffered and lost at exit is an unwritten report too.
- **Nothing recorded:** every exit 2 appends no savings log line, no session keys and no telemetry line. That rule
  stands as it is (SPEC-savings, WO-cli-5). A report no one received saved no one any reading.
- **Not chosen:**
  - A new exit code. Exit 2 already means that cctao could not answer, and callers treat 2 that way.
  - Keeping the report's code and only warning on stderr. A caller that checks the exit alone would still take a
    lost report for the report's answer.
