# 0018. A link on Windows is any reparse point

- Date: 2026-12-02
- Decided by: the designer, on Nagatha's security finding rlumzlvs#1 (sev 1) and Coord-cli's three points after its
  fix (#5197). Bob is away; it is for his review.
- Spec change:
  - `SPEC-cli.md` WO-cli-5: new bullet, "A link on Windows is any reparse point".
  - `SPEC-platforms.md`, Other differences on Windows: item 4 lists it.
  - `SPEC-savings.md`, The log and the session keys: they point at it.

## Why
- **The promise is that cctao never writes or reads through a link under the home folder.** A planted link there could
  turn a savings line into a write somewhere else. On unix a link is a symbolic link. On Windows std's `is_symlink`
  covers symbolic links and junctions only. A reparse point of another tag passed the look as a regular file or
  folder, and what an open through it reaches is up to that tag's filter driver, not cctao.
- **std cannot read a reparse point's tag.** Telling a cloud-file placeholder from a redirecting tag would need the
  tag, and so a hand-written Windows call in cli, which writes files with std alone. Refusing every reparse point
  keeps the promise with what std gives: the attribute bit, on the look and on the opened handle.
- **The same guard on the folders on the way.** SPEC-cli already refused a link at a folder on the way. On Windows
  that now means any reparse point, or a folder could still lead the write elsewhere.

## The cost, accepted
- In a home folder synced by OneDrive, files and folders can carry the reparse attribute. cctao then writes no
  savings line, telemetry or session keys there, and says nothing, as for any refused path. Install and uninstall
  fail on such a record with its why.
- OneDrive moves Desktop, Documents and Pictures by default, not the profile's `.local` and `.config`, so this falls on
  unusual setups. Whether `cctao state` should say why nothing is recorded is held for Bob's next review.

## Not chosen
- **Refusing only the tags known to redirect** (symbolic link, junction, app execution alias). It needs the tag, so
  hand-written Windows calls in cli. A tag not on the list would pass.
- **Following cloud placeholders.** That trusts a tag std cannot see.
