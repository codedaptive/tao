# 0028. cctao state off and on refuse a linked config; the rest of cctao state as built

- Date: 2026-12-07
- Decided by: the designer, on Coord-cli #6031 and #6086 and Orc-Tao #6070 (cli squash srpypqws, with Kong). Bob is
  away; for his review.
- Spec change:
  - `SPEC-cli.md` WO-cli-state, the off switch: `cctao state off|on` replaces a `state` that is not a bool and keeps
    unknown keys; a `state` table or dotted key is refused as a file that does not parse is; a config that is a link,
    or not a regular file, or under a linked folder, is refused (exit 2, naming the entry); the file is written whole
    through a temporary file; no home folder is exit 2. Reading the config still follows a link.
  - The same section: `output_chars` stays when recording is off; a bad config warns on each check that would record;
    a failed rotation writes nothing; a keys file starts anew when a write would take it past the bound; the size
    units, `(none)` and `(not read: <why>)` in `cctao state`; JSON `state_folder` null and `recording` false with no
    home folder. One new ZIT: a linked config.
  - `SPEC-savings.md`, The log: no line when recording is off.

## Why
- cctao never writes through a link under the home folder (WO-cli-5); the config was the one file it wrote that
  followed one. Writing is where a link can send bytes somewhere unintended.
- Reading is not. A dotfile manager (stow, chezmoi) commonly leaves `~/.config` files as links, and refusing to read
  them would turn the user's switches off without telling them. So reads follow, and only the write refuses, with
  its why.
- The rest is what cli built where the spec was silent; each choice is the plain one and none weakens a check.
