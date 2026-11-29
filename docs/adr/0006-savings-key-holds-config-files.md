# 0006. The savings key holds the files a run reads, config included

- Date: 2026-11-28
- Decided by: Bob, through creator, on a question from the orchestrator; the designer wrote the detail
- Spec change: `SPEC-savings.md`, section "Once per session", the line "The files a run reads join its key, not only
  the files it checks". The rule's `config` file, the config files the engine finds by itself, and every file
  ShellCheck reads for a checked script join a run's key.
- Why: the key held only the files a run checked. A changed `ruff.toml` or `.swiftlint.yml` gives new output from
  unchanged files, and that run counted as a repeat. The same held for a file ShellCheck reads that cctao did not
  list. A run with new output must count again.
