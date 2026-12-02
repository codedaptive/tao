#!/bin/sh
# linux_run.sh: Code Chi Tao's whole suite run for real on Linux, under WSL on the Windows machine, from this Mac
# (SPEC-platforms: the Linux run is made the same way as scripts/windows_run.sh). Usage: sh scripts/linux_run.sh
# [<commit>] (default develop). Below, <short> is the commit's first 12 hex digits.
#
# The commit is pushed to origin as a throwaway branch, ci/<short>, so a commit on no branch (a request's) can be
# tested too; the branch is deleted after the run. In WSL's default distribution, the steps clone tao at the
# commit into <wsl home>/tao-ci/<short>/, on the Linux file system, and cargo fetches ccvcslib by the tag Cargo.lock
# pins, through the git CLI. There they run the whole suite as scripts/test_one.sh defines it: cargo test --workspace
# --locked over the unit and integration groups and the binaries' own tests (--bins, which test_one.sh does not run),
# then the validation group of each crate that has one, in release, as
# on the Mac but without the acceptance report (ACCEPT_PARTS stays unset).
# A folder left at that path by an earlier run is removed first, so each run starts from an empty folder.
# It brings back the output and both exit codes into target/linux-run/<short>/out/ (cargo-test.txt, validation.txt,
# exits.txt, whose first line names this run), prints the failing test names, and deletes the folder in WSL. Nothing
# else there is touched: cargo's home is inside the folder.
#
# Exit 0 when both runs exit 0; 1 when either does not; 2 when the run could not be made (no machine, no WSL, no
# git, cargo or cc in WSL, no push, a folder in WSL that could not be cleared or made, a fetch of the commit there
# that failed, or an exits.txt that is not from this run or holds no whole-number exit for either run).
# Settings: LINUX_HOST (default gammaAI), TEMPERARE_REPO (default this checkout).
set -eu

host=${LINUX_HOST:-gammaAI}
repo=${TEMPERARE_REPO:-$(git rev-parse --show-toplevel)}
sha=$(git -C "$repo" rev-parse --verify "${1:-develop}^{commit}") || exit 2
short=$(printf '%s' "$sha" | cut -c1-12)
url=$(git -C "$repo" remote get-url origin) || exit 2
ref="refs/heads/ci/$short"
# A machine that does not answer in 20 s, or stops answering for 2 minutes, ends the run with exit 2 rather than
# hanging.
ssh_opts="-o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 -o ServerAliveCountMax=4"
# ssh logs into PowerShell, which expands $NAME inside a command string, so no command string below holds a `$`: the
# steps go to WSL's bash on stdin, and WSL names its own home.
home=$(ssh $ssh_opts "$host" 'wsl -e printenv HOME' | tr -d '\r') || exit 2
[ -n "$home" ] || exit 2
remote="$home/tao-ci/$short"
out="$repo/target/linux-run/$short"

# The unit and integration groups: every crate's library and binaries (their integration:: modules included), and
# each test target in a crate's tests/ except `validation`.
targets=$(git -C "$repo" ls-tree -r --name-only "$sha" crates \
  | sed -n -e 's|^crates/[^/]*/tests/\([^/]*\)\.rs$|\1|p' -e 's|^crates/[^/]*/tests/\([^/]*\)/main\.rs$|\1|p' \
  | grep -v '^validation$' | sort -u | sed 's/^/--test /' | tr '\n' ' ')
# The validation group: each crate with a tests/validation/main.rs, by its folder name (each crate's package name).
vcrates=$(git -C "$repo" ls-tree -r --name-only "$sha" crates \
  | sed -n 's|^crates/\([^/]*\)/tests/validation/main\.rs$|\1|p' | sort -u | tr '\n' ' ')

# Pushed from a throwaway bare repository that borrows this one's objects (alternates), so the push and the delete
# write nothing in the shared repository (scripts/windows_run.sh says why).
stage=$(mktemp -d)
# Names this run in its exits.txt, so an exits.txt an earlier run left in WSL is never read as this one's.
run_id=$(basename "$stage")
trap 'git -C "$stage/push.git" push -q "$url" ":$ref" || echo "linux_run: could not delete $ref on origin"; rm -rf "$stage"' EXIT
objects=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)/objects
git init -q --bare "$stage/push.git"
printf '%s\n' "$objects" > "$stage/push.git/objects/info/alternates"
git -C "$stage/push.git" push -q "$url" "$sha:$ref" || exit 2

# The steps in WSL, in bash. They are one function called on the last line, so bash has read the whole script before
# any step runs, and the steps read /dev/null: a program reading stdin cannot swallow the rest of the script.
# Without git, cargo or cc, or when the folder cannot be cleared and made or the commit fetched, they write no
# exits.txt and exit 3, which this side reports as exit 2.
cat > "$stage/run.sh" <<EOF
run() {
  # WSL appends the Windows PATH (/mnt/c/...); dropped, so the run finds only Linux programs (a Windows git or cargo
  # would build for Windows, not Linux).
  PATH=\$(printf '%s' "\$PATH" | tr ':' '\n' | grep -v '^/mnt/' | tr '\n' ':')
  # A non-login bash does not read the profile that puts rustup's cargo on PATH.
  export PATH="\$HOME/.cargo/bin:\${PATH%:}"
  for p in git cargo cc; do
    command -v "\$p" > /dev/null || { echo "linux_run: no \$p in WSL" >&2; exit 3; }
  done
  # A folder an earlier run left is removed, so the run starts from an empty one.
  rm -rf '$remote' && mkdir -p '$remote/out' && cd '$remote' || exit 3
  # WSL's git has a broken credential helper; GitHub's public repositories need none, and git must never wait on a
  # prompt.
  export GIT_TERMINAL_PROMPT=0
  git init -q src && git -C src fetch -q '$url' '$ref' && git -C src checkout -q $sha ||
    { echo "linux_run: could not fetch $sha" >&2; exit 3; }
  export CARGO_HOME='$remote/cargo-home'
  export RUSTUP_HOME="\$HOME/.rustup"
  export CARGO_NET_GIT_FETCH_WITH_CLI=true
  cd src
  cargo test --workspace --locked --lib --bins $targets --no-fail-fast > ../out/cargo-test.txt 2>&1
  test=\$?
  validation=0
  # Every crate's validation runs; the first non-zero exit is the group's.
  for c in $vcrates; do
    cargo test --locked --release -p "\$c" --test validation --no-fail-fast >> ../out/validation.txt 2>&1
    rc=\$?
    [ "\$validation" != 0 ] || validation=\$rc
  done
  [ -n '$vcrates' ] || echo 'no crate has a validation target' > ../out/validation.txt
  printf 'run=%s\ncargo_test=%s\nvalidation=%s\n' '$run_id' "\$test" "\$validation" > ../out/exits.txt
}
run < /dev/null
EOF

# Run, fetch, delete. The folder goes even when the run fails.
rc=0
ssh $ssh_opts "$host" 'wsl -e bash -s' < "$stage/run.sh" || rc=2
rm -rf "$out"
mkdir -p "$out"
ssh $ssh_opts "$host" "wsl -e tar -c -f - -C '$remote' out" | tar -x -f - -C "$out" || rc=2
ssh $ssh_opts "$host" "wsl -e rm -rf '$remote'" || printf '%s\n' "linux_run: could not remove $remote on $host"

exits="$out/out/exits.txt"
if [ ! -f "$exits" ]; then
  printf '%s\n' "linux_run: $short on $host: no result came back"
  exit 2
fi
if [ "$(sed -n 's/^run=//p' "$exits")" != "$run_id" ]; then
  printf '%s\n' "linux_run: $short on $host: no result came back (exits.txt is not from this run)"
  exit 2
fi
test_rc=$(sed -n 's/^cargo_test=//p' "$exits")
val_rc=$(sed -n 's/^validation=//p' "$exits")
# exits.txt lacking either line, or holding one that is not a whole number, is no test result: the run was not made.
for v in "$test_rc" "$val_rc"; do
  case "$v" in
    "" | *[!0-9]*)
      printf '%s\n' "linux_run: $short on $host: no result came back (exits.txt lacks an exit code)"
      exit 2
      ;;
  esac
done
printf '%s\n' "linux_run: $short on $host: cargo test exit $test_rc, validation exit $val_rc"
grep -a -h '^test .* FAILED' "$out/out/cargo-test.txt" "$out/out/validation.txt" || true
printf '%s\n' "linux_run: output in $out/out"
[ "$rc" = 0 ] || exit "$rc"
[ "$test_rc" = 0 ] && [ "$val_rc" = 0 ] && exit 0
exit 1
