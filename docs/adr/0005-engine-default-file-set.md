# 0005. An engine's files are the ones it checks by itself

- Date: 2026-11-28
- Decided by: the designer, from a question by the engines lane
- Spec change: `SPEC-engines.md`, the line "The files an engine checks are the files it checks by itself"; ruff's
  set includes notebooks (`*.ipynb`).
- Why: ruff checks notebooks by default, but cctao's list of Python files left them out, so a ruff rule's run files
  missed notebooks and a folder of notebooks read as covering nothing. The engine decides what it checks; cctao's
  list must not be narrower.
