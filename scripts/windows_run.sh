#!/bin/sh
# windows_run.sh: Code Chi Tao's whole suite run for real on the Windows machine, from this Mac
# (PLAN-finish-tao-2026-11-25 step 3; Bob via creator #3447). Copied from tensile develop:scripts/windows_run.sh,
# without its second run of the ccjin it builds (Tao builds none). Usage: sh scripts/windows_run.sh [<commit>]
# (default develop). Below, <short> is the commit's first 12 hex digits.
#
# The machine clones from GitHub: the commit is pushed to origin as a throwaway branch, ci/<short>, so a commit on no
# branch (a request's) can be tested too; the branch is deleted after the run. The machine clones tao at the
# commit into <home>\tao-ci\<short>\, under the home of the user ssh logs in as, and cargo fetches ccvcslib by the tag
# Cargo.lock pins, through the git CLI. There it runs the whole suite as scripts/test_one.sh defines it: cargo test
# --workspace --locked over the unit and integration groups and the binaries' own tests (--bins, which test_one.sh
# does not run), then the validation group of each crate that has one,
# in release, as on the Mac but without the acceptance report (ACCEPT_PARTS stays unset).
# A folder left at that path by an earlier run is removed first, so each run starts from an empty folder.
# It brings back the output and both exit codes into target/windows-run/<short>/out/ (cargo-test.txt, validation.txt,
# exits.txt, whose first line names this run), prints the failing test names, and deletes the folder on the machine.
# Nothing else there is touched: cargo's home is inside the folder.
#
# Exit 0 when both runs exit 0; 1 when either does not; 2 when the run could not be made (no machine, no push, a
# folder on the machine that could not be cleared or made, a fetch of the commit there that failed, or an exits.txt
# that is not from this run or holds no whole-number exit for either run).
# Settings: WINDOWS_HOST (default gammaAI), TEMPERARE_REPO (default this checkout).
set -eu

host=${WINDOWS_HOST:-gammaAI}
repo=${TEMPERARE_REPO:-$(git rev-parse --show-toplevel)}
sha=$(git -C "$repo" rev-parse --verify "${1:-develop}^{commit}") || exit 2
short=$(printf '%s' "$sha" | cut -c1-12)
url=$(git -C "$repo" remote get-url origin) || exit 2
ref="refs/heads/ci/$short"
# A machine that does not answer in 20 s, or stops answering for 2 minutes, ends the run with exit 2 rather than
# hanging.
ssh_opts="-o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 -o ServerAliveCountMax=4"
# The folder goes under the home of the user ssh logs in as, which the machine names, so no user name is written here.
home=$(ssh $ssh_opts "$host" 'Write-Output $env:USERPROFILE' | tr -d '\r') || exit 2
[ -n "$home" ] || exit 2
remote="$home\\tao-ci\\$short"
out="$repo/target/windows-run/$short"

# The unit and integration groups: every crate's library and binaries (their integration:: modules included), and
# each test target in a crate's tests/ except `validation`.
targets=$(git -C "$repo" ls-tree -r --name-only "$sha" crates \
  | sed -n -e 's|^crates/[^/]*/tests/\([^/]*\)\.rs$|\1|p' -e 's|^crates/[^/]*/tests/\([^/]*\)/main\.rs$|\1|p' \
  | grep -v '^validation$' | sort -u | sed 's/^/--test /' | tr '\n' ' ')
suite="cargo test --workspace --locked --lib --bins $targets"
# The validation group: each crate with a tests/validation/main.rs, by its folder name (each crate's package name).
vcrates=$(git -C "$repo" ls-tree -r --name-only "$sha" crates \
  | sed -n 's|^crates/\([^/]*\)/tests/validation/main\.rs$|\1|p' | sort -u)

# Pushed from a throwaway bare repository that borrows this one's objects (alternates), so the push and the delete
# write nothing in the shared repository (a push from the shared one can be followed by a jj import in an
# open request folder abandoning that request's commits).
stage=$(mktemp -d)
# Names this run in its exits.txt, so an exits.txt an earlier run left on the machine is never read as this one's.
run_id=$(basename "$stage")
trap 'git -C "$stage/push.git" push -q "$url" ":$ref" || echo "windows_run: could not delete $ref on origin"; rm -rf "$stage"' EXIT
objects=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)/objects
git init -q --bare "$stage/push.git"
printf '%s\n' "$objects" > "$stage/push.git/objects/info/alternates"
git -C "$stage/push.git" push -q "$url" "$sha:$ref" || exit 2

# The steps on the machine, in PowerShell 5.1. cmd /c does the redirection, which PowerShell 5.1 would write as
# UTF-16. Errors stay 'Continue' (5.1's 'Stop' turns a native program's stderr under 2>&1 into errors), so each git
# step's exit code is checked: when one fails the steps write no exits.txt and exit 3, which this side reports as exit
# 2. Set-Location and New-Item stop the script when they fail, rather than letting it go on in another folder.
cat > "$stage/run.ps1" <<EOF
\$ErrorActionPreference = 'Continue'
Set-Location -ErrorAction Stop '$remote'
New-Item -ItemType Directory -Force -Path out -ErrorAction Stop | Out-Null
git init -q src 2>&1 | Out-Null
if (\$LASTEXITCODE -eq 0) { git -C src fetch -q '$url' '$ref' 2>&1 | Out-Null }
if (\$LASTEXITCODE -eq 0) { git -C src checkout -q $sha 2>&1 | Out-Null }
if (\$LASTEXITCODE -ne 0) { Write-Output 'windows_run: could not fetch $sha'; exit 3 }
\$env:CARGO_HOME = '$remote\\cargo-home'
\$env:RUSTUP_HOME = "\$env:USERPROFILE\\.rustup"
# cargo's own git cannot use the machine's GitHub login (gh's credential helper); the git CLI can.
\$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
Set-Location src
cmd /c "$suite --no-fail-fast > ..\\out\\cargo-test.txt 2>&1"
\$test = \$LASTEXITCODE
\$validation = 0
EOF
if [ -z "$vcrates" ]; then
  printf '%s\n' "Set-Content -Encoding ascii -Path ..\\out\\validation.txt -Value 'no crate has a validation target'" \
    >> "$stage/run.ps1"
fi
# Every crate's validation runs; the first non-zero exit is the group's.
for c in $vcrates; do
  cat >> "$stage/run.ps1" <<EOF
cmd /c "cargo test --locked --release -p $c --test validation --no-fail-fast >> ..\\out\\validation.txt 2>&1"
if (\$LASTEXITCODE -ne 0 -and \$validation -eq 0) { \$validation = \$LASTEXITCODE }
EOF
done
# PowerShell expands $test and $validation; the run id is written in here.
printf 'Set-Content -Encoding ascii -Path ..\\out\\exits.txt -Value "run=%s","cargo_test=$test","validation=$validation"\n' \
  "$run_id" >> "$stage/run.ps1"

# Clear and make the folder, ship the steps, run, fetch, delete. A leftover folder is removed first and the folder is
# made without -Force, so one that could not be cleared ends the run with exit 2 before anything runs. Once the
# machine's folder is made it goes even when a step fails: a failed upload skips the run, not the removal.
ssh $ssh_opts "$host" "if (Test-Path -LiteralPath '$remote') { Remove-Item -Recurse -Force -LiteralPath '$remote' -ErrorAction Stop }; New-Item -ItemType Directory -Path '$remote' -ErrorAction Stop | Out-Null" || exit 2
rc=0
COPYFILE_DISABLE=1 tar -c -f - -C "$stage" run.ps1 | ssh $ssh_opts "$host" "tar -x -f - -C '$remote'" || rc=2
if [ "$rc" = 0 ]; then
  ssh $ssh_opts "$host" "powershell -NoProfile -ExecutionPolicy Bypass -File '$remote\\run.ps1'" || rc=2
fi
rm -rf "$out"
mkdir -p "$out"
ssh $ssh_opts "$host" "tar -c -f - -C '$remote' out" | tar -x -f - -C "$out" || rc=2
# Messages go through printf '%s': sh's echo reads a Windows path's backslashes as escapes (\t as a tab).
ssh $ssh_opts "$host" "Remove-Item -Recurse -Force '$remote'" ||
  printf '%s\n' "windows_run: could not remove $remote on $host"

exits="$out/out/exits.txt"
if [ ! -f "$exits" ]; then
  printf '%s\n' "windows_run: $short on $host: no result came back"
  exit 2
fi
if [ "$(sed -n 's/^run=//p' "$exits" | tr -d '\r')" != "$run_id" ]; then
  printf '%s\n' "windows_run: $short on $host: no result came back (exits.txt is not from this run)"
  exit 2
fi
test_rc=$(sed -n 's/^cargo_test=//p' "$exits" | tr -d '\r')
val_rc=$(sed -n 's/^validation=//p' "$exits" | tr -d '\r')
# exits.txt lacking either line, or holding one that is not a whole number (digits, at most one leading minus: a
# Windows status such as -1073741819 is negative), is no test result: the run was not made.
for v in "$test_rc" "$val_rc"; do
  case "${v#-}" in
    "" | *[!0-9]*)
      printf '%s\n' "windows_run: $short on $host: no result came back (exits.txt lacks an exit code)"
      exit 2
      ;;
  esac
done
printf '%s\n' "windows_run: $short on $host: cargo test exit $test_rc, validation exit $val_rc"
grep -a -h '^test .* FAILED' "$out/out/cargo-test.txt" "$out/out/validation.txt" | tr -d '\r' || true
printf '%s\n' "windows_run: output in $out/out"
[ "$rc" = 0 ] || exit "$rc"
[ "$test_rc" = 0 ] && [ "$val_rc" = 0 ] && exit 0
exit 1
