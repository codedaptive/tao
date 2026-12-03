#!/bin/bash
# ci_engines_unix.sh: installs the engines Code Chi Tao's suite runs, at the versions 0.5.0 was accepted with
# (docs/reference/ENGINES.md), on a GitHub Linux (x86_64) or macOS runner. Programs go into ~/.local/bin, big trees
# into ~/.local/opt; never into /usr/bin or /bin, which the validation group's narrow PATHs (`cctao_path_for`) end with
# and take to hold no engine. Downloads are kept in ~/.cache/tao-engines and not fetched again when present, so the
# workflow can cache them. The runtimes (node, go, java, ruby, php, uv, rustup's clippy) come from the workflow.
# Each step logs and the next runs when one fails; the summary prints each engine's path and version, or MISSING.
# Exit 0 when every engine is there, 1 when one is not, 2 on a platform it has no engine set for. Periphery has no
# Linux release, so it is skipped there.
# The family files under ci_engines/ hold the install_* steps, called by name from the loop below (install_uv_tools
# is called just before it); each step logs and fails the same way.
set -u

B="$HOME/.local/bin"
O="$HOME/.local/opt"
C="$HOME/.cache/tao-engines"
mkdir -p "$B" "$O" "$C" "$HOME/.cargo/bin"
export PATH="$B:$HOME/.cargo/bin:$PATH"
failed=""

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) os=linux ;;
  Darwin-arm64) os=mac; arm=1 ;;
  Darwin-x86_64) os=mac; arm=0 ;;
  *) echo "ci_engines: no engine set for $(uname -s) $(uname -m)" >&2; exit 2 ;;
esac

# Sourced before the cd below, while $0's folder is still found from the workflow's working directory.
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=SCRIPTDIR/ci_engines/unix_common.sh
. "$here/ci_engines/unix_common.sh"
# shellcheck source=SCRIPTDIR/ci_engines/unix_python.sh
. "$here/ci_engines/unix_python.sh"
# shellcheck source=SCRIPTDIR/ci_engines/unix_releases.sh
. "$here/ci_engines/unix_releases.sh"
# shellcheck source=SCRIPTDIR/ci_engines/unix_swift.sh
. "$here/ci_engines/unix_swift.sh"
# shellcheck source=SCRIPTDIR/ci_engines/unix_llvm.sh
. "$here/ci_engines/unix_llvm.sh"
# shellcheck source=SCRIPTDIR/ci_engines/unix_runtimes.sh
. "$here/ci_engines/unix_runtimes.sh"
T=$(mktemp -d)

cd "$T" || exit 2
install_uv_tools
for step in ast_grep cargo_audit hadolint gitleaks vale shellcheck actionlint golangci_lint swiftlint periphery \
  clang_tidy dart pmd detekt rubocop phpstan npm_tools; do
  log "$step"
  "install_$step" || fail "$step"
done
cd "$HOME" && rm -rf "$T"

log SUMMARY
engines="cargo-clippy ruff pylint mypy vulture yamllint sqlfluff ast-grep cargo-audit gitleaks hadolint vale shellcheck
  actionlint golangci-lint swiftlint clang-tidy dart pmd detekt rubocop phpstan eslint stylelint markdownlint-cli2"
[ "$os" = mac ] && engines="$engines periphery"
for t in $engines git cargo go node java ruby php; do
  p=$(command -v "$t") || { printf '%s\tMISSING\n' "$t"; failed="$failed $t"; continue; }
  v=$( { "$t" --version 2>&1 || "$t" version 2>&1 || "$t" -version 2>&1; } | grep -m1 -E '[0-9]+\.[0-9]+')
  printf '%s\t%s\t%s\n' "$t" "$p" "$v"
done
# The tests read the fetched database through TAO_TEST_ADVISORY_DB (SPEC-platforms, The home folder).
if [ -d "$HOME/.cargo/advisory-db" ]; then
  [ -z "${GITHUB_ENV:-}" ] || echo "TAO_TEST_ADVISORY_DB=$HOME/.cargo/advisory-db" >> "$GITHUB_ENV"
else
  echo "advisory-db MISSING"; failed="$failed advisory-db"
fi
[ -z "$failed" ] && exit 0
echo "ci_engines: failed or missing:$failed"
exit 1
