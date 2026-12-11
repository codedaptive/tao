# 0039. Install offers Grok Build, not Cursor

- Date: 2026-12-11. Accepted, not built: it is built after the stop on new work lifts.
- Decided by: Bob, 2026-12-11, through creator #7656: drop Cursor from the harnesses the installer offers, and add
  Grok Build, desktop and CLI; the installer asks per harness and changes nothing without a yes. One `grok` target
  for both, and `--target cursor` as a usage error, are the designer's calls.
- Spec change: SPEC-cli WO-cli-4 ("The harnesses offered") and SPEC-platforms' folder table. `cctao install`
  offers `claude`, `codex` and `grok`. The grok skill is `~/.grok/skills/cctao/SKILL.md`, or `.grok/skills/` at the
  project top with `--location local`. Install never writes `.cursor`; uninstall still removes a recorded cursor
  skill.

## Why
- The desktop app and the CLI run the same agent host from `~/.grok` (on this Mac its `agent-host-version.json`
  reads 2.0.15, as the CLI does) and read the same skill folders (Grok's README: `./.grok/skills/`,
  `<repo_root>/.grok/skills/`, `~/.grok/skills/`). Two targets would write one file twice.
- cctao wires a skill only (no MCP for Tao), so nothing goes through `grok mcp` or `config.toml`.
- A removed target given by name is refused with its reason, rather than read as unknown, so a script that still
  names cursor is told why it stopped.
- The record keeps what an earlier install wrote, so uninstall still removes a cursor skill without offering
  cursor to install.
