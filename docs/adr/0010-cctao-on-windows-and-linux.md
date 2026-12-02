# 0010. cctao on Windows and Linux: the binary's name, the home folder, install, and the proof on each platform

- Date: 2026-12-01
- Decided by: the designer, on Bob's order through creator #4959 (2026-12-01): "cctao must run on macOS, Linux AND
  Windows"; "settle the Windows binary name and state folder in the spec with an ADR (no further question to Bob)".
  Bob is away; it is written for his review on his return.
- Spec change:
  - `SPEC-platforms.md`, new: where each platform is proven, gates, the home folder, names and folders, install and
    uninstall on Windows, the other differences on Windows, release, tests, and Done for milestone tao 10;
  - `SPEC-cli.md` WO-cli-4: the Windows paragraph, which held the design for Bob, now gives the Windows form, and
    the placement and tests lines name it; WO-cli-5: the telemetry file's Windows place, and tests set the platform's
    home variable;
  - `SPEC-savings.md`: HOME and `~` are the home folder of SPEC-platforms;
  - `SPEC-rename.md`: the Windows line points at the new form, and the Windows run stops being only a note from
    v0.7.0.

## Why
- **`cctao.exe`.** Windows starts a program by its bare name only when the file has an extension that PATHEXT lists.
  cargo already builds `cctao.exe`. The program keeps one name, as SPEC-rename has it: no second name and no link.
- **USERPROFILE, and never HOME, on Windows.**
  - PowerShell and cmd set no HOME. Git Bash sets one, and it can name another folder. Reading HOME when it is set
    would give one user two state folders, depending on the shell they ran cctao from.
  - cargo's and rustup's `home` crate takes USERPROFILE on Windows. It exists because using HOME there "causes
    surprising situations" (home 0.5.9, `src/lib.rs:4-5`).
  - The harness folders install writes into (`.claude`, `.codex`, `.cursor`) sit in the profile folder on Windows.
- **The same folders under the home on every platform.** Install and the files cctao keeps build their paths from
  one home folder (`InstallPaths::under`, the `home_files` helpers). One layout keeps one code path, one set of docs
  and one set of tests. pipx and uv put the commands they install in `%USERPROFILE%\.local\bin` on Windows too.
- **No file mode on Windows.** Windows has no exec bit. It starts a program by its extension.
- **The PATH note ignores case on Windows.** Windows folder names are not case-sensitive. So `C:\users\bob\.local\bin\`
  on PATH is the same folder, and saying it is missing would be false.
- **Install edits no PATH.** On unix it edits no shell profile. On Windows, a change to the user's PATH in the
  registry would reach every program that user starts.
- **Uninstall moves a running `cctao.exe` aside.**
  - `cctao uninstall` is found on PATH, so the file it must remove is nearly always the program running. Windows
    will not delete a running program's file, but it will rename it. Without this step, uninstall would fail on
    Windows almost every time.
  - Moving the file into the temporary folder takes it off PATH at once and lets the bin folder be removed. What is
    left sits where the system clears temporary files.
- **sqlfluff gets USERPROFILE as well.** cctao sets sqlfluff's HOME so that it reads only the repository's configs.
  Python on Windows finds `~` from USERPROFILE, so without this sqlfluff would read the user's own config there.
- **The whole suite, validation included, on Windows and Linux.**
  - Bob's words are "the whole test suite on each". The validation group is what runs the built binary: install
    into a temporary home, a check with nothing but PATH and the home folder. Without it, the library would be
    proven on those platforms but the program would not.
  - An engine that publishes no release for a platform is the one engine gap allowed, and its gate names it.
- **Linux under WSL.** That is Bob's order. Linux had a type-check only (PLAN-finish-tao step 3).
- **Release.** Bob: "Release as v0.7.0 when all three pass." That later releases are cut the same way is the
  designer's reading of the charter's "macOS, Linux or Windows" as a standing need. It is for Bob's review.

## Not chosen
- **Windows' own folders for apps:** `%LOCALAPPDATA%\Programs\cctao\cctao.exe`, config in `%APPDATA%\cctao`, state in
  `%LOCALAPPDATA%\cctao`. That is three variables and a second layout in the code, the docs and the tests, for a
  tool whose harness folders are already dot folders in the profile.
- **HOME when set, else USERPROFILE, as git does:** one user could get two state folders, by shell.
- **Refusing install on Windows,** as Wuji's ADR 0024 did: Bob's order is that install works there.
- **Leaving the running binary for the user to delete:** the record would no longer name the file at the binary
  path. A later install would then keep it as "not placed by cctao install" and never replace it.
- **A helper process that deletes the binary after uninstall exits,** as rustup does: cli starts no program itself
  (SPEC-cli WO-cli-4).

## Amended 2026-12-02: uninstall removes the running binary last, and never points at it once it is gone
- Decided by: the designer, on Nagatha's finding rlumzlvs#2 through Coord-cli #5162. Bob is away; it is for his
  review.
- Spec change: `SPEC-cli.md` WO-cli-4, `cctao uninstall`, gains the order and the `next:` line of a failure.
- Why: cli removed the running binary before every other file. A later failure then told the user to run
  `cctao uninstall` again, on Unix and on Windows, when the program that line names was already deleted or moved away.
  - With the binary removed last of the files, a failure on any other file leaves it in place, so "run it again" is
    true.
  - Once it is gone, only folders install made and perhaps the record are left. Removing those by hand needs no
    program, so the line names them.
- Not chosen:
  - **Naming a copy to run instead.** On Windows the moved file would serve, but on Unix the deleted binary leaves
    no copy at all.
  - **Removing the binary after the folders.** Its own folder would still hold it when the folder's turn came, so
    the folder would be left behind.
