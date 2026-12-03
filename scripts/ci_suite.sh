#!/bin/sh
# ci_suite.sh: the one command line of Code Chi Tao's whole suite (SPEC-platforms, "The whole suite"), the groups of
# scripts/test_one.sh: the unit and integration groups, as one cargo test over every crate's library and binaries
# (their integration:: modules included) and every test target in a crate's tests/ except `validation`; then the
# validation group of each crate that has one, in release. scripts/windows_run.sh, scripts/linux_run.sh and the
# GitHub workflow (.github/workflows/ci.yml) all take the suite from here.
#
# Usage: sh scripts/ci_suite.sh <subcommand>, where <commit> defaults to HEAD of the repository holding this script:
#   targets [<commit>]  prints `--test <t> ...`: each crates/*/tests/<t>.rs and crates/*/tests/<t>/main.rs at the
#                       commit, `validation` left out, each name once.
#   vcrates [<commit>]  prints the crates with a tests/validation/main.rs at the commit, space-separated.
#   command [<commit>]  prints the unit and integration run: cargo test --workspace --locked --lib --bins <targets>.
#   run [<outdir>]      runs the whole suite in the current checkout (default outdir target/ci-suite): the command with
#                       --no-fail-fast into <outdir>/cargo-test.txt, then each vcrate's validation target into
#                       <outdir>/validation.txt; prints each file in a GitHub log group, then the failing tests and
#                       each `failures:` section. The validation checks write their parts into <outdir>/parts
#                       (ACCEPT_PARTS); every case a vcrate's tests/validation/checks.txt lists must write one
#                       (SPEC-accept). A case with no part (missing), a part with no whole Result line (cut short)
#                       or a part ending `Result: NOT RUN (<why>)` is
#                       named and fails the run; the OFF ones (`Result: OFF <platform> (<why>)`, a case kept off
#                       this platform) are listed (SPEC-platforms). Exit 0 when both runs exit 0
#                       and no check is NOT RUN, 1 otherwise, 2 when it could not run (no git or cargo, no commit, an
#                       outdir it could not make).
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)

# The paths under crates/ at the commit.
files() {
  git -C "$repo" ls-tree -r --name-only "${1:-HEAD}" crates
}

targets() {
  list=$(files "${1:-HEAD}") || return 2
  printf '%s\n' "$list" \
    | sed -n -e 's|^crates/[^/]*/tests/\([^/]*\)\.rs$|\1|p' -e 's|^crates/[^/]*/tests/\([^/]*\)/main\.rs$|\1|p' \
    | grep -v '^validation$' | sort -u | sed 's/^/--test /' | tr '\n' ' '
}

vcrates() {
  list=$(files "${1:-HEAD}") || return 2
  printf '%s\n' "$list" | sed -n 's|^crates/\([^/]*\)/tests/validation/main\.rs$|\1|p' | sort -u | tr '\n' ' '
}

command_line() {
  t=$(targets "${1:-HEAD}") || return 2
  printf '%s\n' "cargo test --workspace --locked --lib --bins $t"
}

# Prints a file inside a GitHub log group, so the log folds it.
show() {
  printf '::group::%s\n' "$1"
  cat "$1"
  printf '::endgroup::\n'
}

run() {
  out=${1:-target/ci-suite}
  for p in git cargo; do
    command -v "$p" > /dev/null || { echo "ci_suite: no $p on PATH" >&2; return 2; }
  done
  suite=$(command_line HEAD) || { echo "ci_suite: no commit to read the targets from" >&2; return 2; }
  crates=$(vcrates HEAD) || return 2
  mkdir -p "$out/parts" || return 2
  ACCEPT_PARTS=$(cd "$out/parts" && pwd) || return 2
  # Git Bash on Windows: the tests are native programs and take a Windows path.
  if command -v cygpath > /dev/null; then ACCEPT_PARTS=$(cygpath -m "$ACCEPT_PARTS"); fi
  export ACCEPT_PARTS
  : > "$out/validation.txt" || return 2
  echo "ci_suite: $suite --no-fail-fast"
  $suite --no-fail-fast > "$out/cargo-test.txt" 2>&1
  test_rc=$?
  val_rc=0
  # Every crate's validation runs; the first non-zero exit is the group's.
  for c in $crates; do
    echo "ci_suite: cargo test --locked --release -p $c --test validation --no-fail-fast"
    cargo test --locked --release -p "$c" --test validation --no-fail-fast >> "$out/validation.txt" 2>&1
    rc=$?
    [ "$val_rc" != 0 ] || val_rc=$rc
  done
  [ -n "$crates" ] || echo 'no crate has a validation target' > "$out/validation.txt"
  show "$out/cargo-test.txt"
  show "$out/validation.txt"
  echo "ci_suite: cargo test exit $test_rc, validation exit $val_rc"
  grep -a -h '^test .* FAILED' "$out/cargo-test.txt" "$out/validation.txt"
  # Each `failures:` section: from its header to the `test result:` line that ends it.
  sed -n '/^failures:$/,/^test result:/p' "$out/cargo-test.txt" "$out/validation.txt"
  parts_ok=0
  # Each listed case with no part: a failed check, named missing. A part with no whole Result line (empty, or cut
  # short part way) is NOT RUN, as accept.sh counts it.
  whole='^Result: (PASS|FAIL|NOT RUN \(.*\)|OFF (macos|linux|windows) \(.*\))$'
  for c in $crates; do
    list="$repo/crates/$c/tests/validation/checks.txt"
    [ -f "$list" ] || continue
    while IFS='|' read -r order name _; do
      case "$order" in "" | "#"*) continue ;; esac
      part="$out/parts/$order-$name.md"
      if [ ! -f "$part" ]; then
        echo "ci_suite: missing part (a failed check): $c $order-$name"
        parts_ok=1
      elif ! grep -a -q -E "$whole" "$part"; then
        echo "ci_suite: NOT RUN (its part has no whole Result line, cut short): $c $order-$name"
        parts_ok=1
      fi
    done < "$list"
  done
  # Each check NOT RUN, by its part and its why; then the OFF ones, which fail nothing.
  not_run=$(grep -a -H '^Result: NOT RUN' "$out"/parts/*.md 2>/dev/null)
  if [ -n "$not_run" ]; then
    echo "ci_suite: checks NOT RUN (each fails the run):"
    printf '%s\n' "$not_run"
    parts_ok=1
  fi
  off=$(grep -a -H '^Result: OFF ' "$out"/parts/*.md 2>/dev/null)
  [ -z "$off" ] || { echo "ci_suite: checks kept off this platform:"; printf '%s\n' "$off"; }
  [ "$parts_ok" = 0 ] || return 1
  [ "$test_rc" = 0 ] && [ "$val_rc" = 0 ] && return 0
  return 1
}

case "${1:-}" in
  targets) targets "${2:-HEAD}" || exit 2; echo ;;
  vcrates) vcrates "${2:-HEAD}" || exit 2; echo ;;
  command) command_line "${2:-HEAD}" || exit 2 ;;
  run) run "${2:-}" ;;
  *) echo "usage: ci_suite.sh targets|vcrates|command [<commit>] | run [<outdir>]" >&2; exit 2 ;;
esac
