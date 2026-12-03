# 0021. In the repository, a link on Windows is a symbolic link or a junction

- Date: 2026-12-02
- Decided by: the designer, on Coord-engines' question after WO-engines-windows and Orc-Tao's pick (#5370). Bob is
  away; this is for his review.
- Spec change:
  - `SPEC-engines.md`, the ast-grep check path: the YAML walk runs on every platform, and on Windows a link is a
    symbolic link or a junction.
  - `SPEC-engines-common.md`, the ShellCheck file list: the shebang is read on Windows, and the same meaning of a
    link applies.
  - `SPEC-platforms.md`, Other differences on Windows: new item 5.

## Why
- **The walk and the shebang read exist so that the file read is the repository's own file at its path.** On unix
  they follow no symbolic link. WO-engines-windows built the Windows form by refusing every reparse point, as ADR
  0018 does under the home folder. A OneDrive-synced repository then fails every ast-grep rule as `changed while it
  was opened`, and leaves its extensionless scripts out of ShellCheck. A script left out is a rule that reads clean
  where it was never run.
- **What redirects a name is a name-surrogate reparse point,** a symbolic link or a junction. std's `is_symlink`
  reports exactly those on Windows. Other reparse points, such as a cloud placeholder, a compressed file or a
  deduplicated one, are the file itself, stored another way. Every other tool reads them as the file, and so does
  cctao.
- **The home folder keeps ADR 0018.** There cctao reads and writes its own files, and a refused file only means a
  savings line or a telemetry line is not recorded. In the repository, a refused file fails a rule or hides a
  script, so refusing more than links costs the check its answer.

## Not chosen
- **Refusing every reparse point in the repository, as built:** it fails every ast-grep rule and drops scripts in
  any OneDrive-synced repository, and blocks no redirect that the name-surrogate test misses.
- **Following every reparse point:** on unix a symbolic link is never followed, and a junction redirects just as a
  symbolic link does.
