# 0003. Tokens saved are counted only in an agent session

- Date: 2026-11-28
- Decided by: Bob
- Spec change: `SPEC-savings.md`, the log line gains `session`, and with `CODETEAM_SESSION` unset or empty the
  count is 0: no tokens-saved line and no log line; `--json` still carries `saved`.
- Why: the saving is the output an agent did not have to read. With no agent session nobody was saved anything,
  and the totals the deck shows should count only agents' runs.
