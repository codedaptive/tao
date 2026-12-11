# 0037. Import refuses a settings file the search would reach next

- Date: 2026-12-11
- Decided by: the designer, 2026-12-11, on Orc #7508 (Coord-cli #7507; Coord-cli's first pick in #7227). It
  reverses the designer's earlier line from Orc #7277: import took the found file and left the others in place.
- Spec change: SPEC-engine-settings, section 2 (Which file, the refusals) and section 3 (restore). `cctao import
  ruff` refuses, exit 2, changing nothing, when another settings file sits where the search would reach after the
  found one: a later name beside it, or a settings file in any folder above it up to the repository's top, readable
  or not. Each is named with `remove or merge it, then import again`. Import no longer leaves such a file in place.

## Why
- Once import renames or cuts the found file, cctao's search and ruff's own go on to the next settings file. That
  file becomes the project's settings: its selectors give `ruff-project` findings, and its silencers apply. The check
  after the import then gives different findings, which section 2's proof forbids.
- Refusing changes nothing and names what to fix. Importing several files at once would need a merge of ruff
  settings that cctao does not make; ruff resolves them, cctao does not.
- With no other settings file left on the search's path, a file that hides a restored one can only have been made
  after the import, so restore's refusals stay as they were.
