#!/bin/bash
# ci_engines_unix.sh: installs the engines Code Chi Tao's suite runs, at the versions 0.5.0 was accepted with
# (docs/reference/ENGINES.md), on a GitHub Linux (x86_64) or macOS runner. Programs go into ~/.local/bin, big trees
# into ~/.local/opt; never into /usr/bin or /bin, which the validation group's narrow PATHs (`cctao_path_for`) end with
# and take to hold no engine. Downloads are kept in ~/.cache/tao-engines and not fetched again when present, so the
# workflow can cache them. The runtimes (node, go, java, ruby, php, uv, rustup's clippy) come from the workflow.
# Each step logs and the next runs when one fails; the summary prints each engine's path and version, or MISSING.
# Exit 0 when every engine is there, 1 when one is not, 2 on a platform it has no engine set for. Periphery has no
# Linux release, so it is skipped there.
# The install_* steps are called by name from the loop below.
# shellcheck disable=SC2329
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
# pick <linux> <mac arm64> <mac x86_64>: the word for this platform.
pick() {
  if [ "$os" = linux ]; then echo "$1"; elif [ "$arm" = 1 ]; then echo "$2"; else echo "$3"; fi
}

log() { printf '== %s\n' "$*"; }
fail() { printf '!! %s failed\n' "$1"; failed="$failed $1"; }
# get <file> <url>: the download in the cache, fetched once.
get() {
  [ -s "$C/$1" ] && return 0
  curl -fsSL --retry 3 -o "$C/$1.part" "$2" && mv "$C/$1.part" "$C/$1"
}
gh_url() { echo "https://github.com/$1/releases/download/$2/$3"; }
# fresh <dir>: an empty scratch folder for one archive.
fresh() { rm -rf "$1" && mkdir -p "$1"; }
T=$(mktemp -d)

install_uv_tools() {
  for p in ruff==0.17.4 pylint==4.1.4 mypy==2.4.1 vulture==2.16 yamllint==1.38.0 sqlfluff==4.5.0; do
    log "uv $p"
    UV_TOOL_BIN_DIR="$B" uv tool install --force "$p" || fail "$p"
  done
}

install_ast_grep() {
  a="app-$(pick x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin).zip"
  get "ast-grep-0.51.1-$a" "$(gh_url ast-grep/ast-grep 0.51.1 "$a")" && fresh "$T/sg" \
    && unzip -o -q "$C/ast-grep-0.51.1-$a" -d "$T/sg" && install -m 755 "$T/sg/ast-grep" "$T/sg/sg" "$B/"
}

install_cargo_audit() {
  t=$(pick x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin)
  a="cargo-audit-$t-v0.23.0.tgz"
  get "$a" "$(gh_url rustsec/rustsec cargo-audit%2Fv0.23.0 "$a")" && fresh "$T/ca" && tar -xzf "$C/$a" -C "$T/ca" \
    && install -m 755 "$(find "$T/ca" -name cargo-audit -type f | head -1)" "$HOME/.cargo/bin/" \
    && cargo audit update-db
}

# tarball <name> <repo> <tag> <asset> <member>: a program from a .tar.gz or .tar.xz release.
tarball() {
  get "$4" "$(gh_url "$2" "$3" "$4")" && fresh "$T/$1" && tar -xf "$C/$4" -C "$T/$1" \
    && install -m 755 "$T/$1/$5" "$B/$1"
}

install_hadolint() {
  a="hadolint-$(pick linux-x86_64 macos-arm64 macos-x86_64)"
  get "$a-2.15.1" "$(gh_url hadolint/hadolint v2.15.1 "$a")" && install -m 755 "$C/$a-2.15.1" "$B/hadolint"
}

# The Linux zip holds a dynamic swiftlint, which needs libxml2.so.2, and swiftlint-static, which needs nothing: the
# static one is installed.
install_swiftlint() {
  a=$(pick swiftlint_linux_amd64.zip portable_swiftlint.zip portable_swiftlint.zip)
  exe=$(pick swiftlint-static swiftlint swiftlint)
  get "swiftlint-0.65.1-$a" "$(gh_url realm/SwiftLint 0.65.1 "$a")" && fresh "$T/sl" \
    && unzip -o -q "$C/swiftlint-0.65.1-$a" -d "$T/sl" \
    && install -m 755 "$(find "$T/sl" -name "$exe" -type f | head -1)" "$B/swiftlint"
}

install_periphery() {
  [ "$os" = mac ] || { log "periphery: no Linux release, skipped"; return 0; }
  get periphery-3.8.0.zip "$(gh_url peripheryapp/periphery 3.8.0 periphery-3.8.0.zip)" && fresh "$O/periphery" \
    && unzip -o -q "$C/periphery-3.8.0.zip" -d "$O/periphery" \
    && ln -sf "$(find "$O/periphery" -name periphery -type f | head -1)" "$B/periphery"
}

# clang-tidy alone, with lib/ (its builtin headers under lib/clang, and any shared library it links), from LLVM's
# 2 GB Linux archive; the cache keeps the extracted pieces, not the archive. macOS has no release: Homebrew's LLVM.
install_clang_tidy() {
  if [ "$os" = mac ]; then
    HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_CLEANUP=1 brew install llvm && ln -sf "$(brew --prefix llvm)/bin/clang-tidy" "$B/clang-tidy"
    return
  fi
  piece="$C/llvm-23.1.6-clang-tidy.tar"
  if [ ! -s "$piece" ]; then
    curl -fsSL --retry 3 -o "$T/llvm.tar.xz" \
      "$(gh_url llvm/llvm-project llvmorg-23.1.6 LLVM-23.1.6-Linux-X64.tar.xz)" || return 1
    fresh "$T/llvm" && tar -xJf "$T/llvm.tar.xz" -C "$T/llvm" --strip-components=1 --wildcards \
      '*/bin/clang-tidy' '*/lib/clang/*' '*/lib/lib*.so*' || return 1
    rm -f "$T/llvm.tar.xz"
    tar -cf "$piece.part" -C "$T/llvm" . && mv "$piece.part" "$piece" || return 1
  fi
  fresh "$O/llvm" && tar -xf "$piece" -C "$O/llvm" && ln -sf "$O/llvm/bin/clang-tidy" "$B/clang-tidy"
}

install_dart() {
  a="dartsdk-$(pick linux-x64 macos-arm64 macos-x64)-release.zip"
  get "dart-3.14.1-$a" "https://storage.googleapis.com/dart-archive/channels/stable/release/3.14.1/sdk/$a" \
    && rm -rf "$O/dart-sdk" && unzip -o -q "$C/dart-3.14.1-$a" -d "$O" && ln -sf "$O/dart-sdk/bin/dart" "$B/dart"
}

# wrap <name> <launcher>: a script that runs a Java launcher with the JAVA_HOME in effect now, since the tests run
# cctao with an environment that has no JAVA_HOME.
wrap() {
  printf '#!/bin/sh\nexport JAVA_HOME="%s"\nexec "%s" "$@"\n' "${JAVA_HOME:?JAVA_HOME is not set}" "$2" > "$B/$1" \
    && chmod 755 "$B/$1"
}

install_pmd() {
  get pmd-dist-7.29.0-bin.zip "$(gh_url pmd/pmd pmd_releases%2F7.29.0 pmd-dist-7.29.0-bin.zip)" \
    && rm -rf "$O/pmd-bin-7.29.0" && unzip -o -q "$C/pmd-dist-7.29.0-bin.zip" -d "$O" \
    && wrap pmd "$O/pmd-bin-7.29.0/bin/pmd"
}

install_detekt() {
  get detekt-cli-1.23.8.zip "$(gh_url detekt/detekt v1.23.8 detekt-cli-1.23.8.zip)" \
    && rm -rf "$O/detekt-cli-1.23.8" && unzip -o -q "$C/detekt-cli-1.23.8.zip" -d "$O" \
    && wrap detekt "$O/detekt-cli-1.23.8/bin/detekt-cli"
}

install_rubocop() {
  gem install --no-document rubocop -v 1.92.3 && ln -sf "$(ruby -e 'print Gem.bindir')/rubocop" "$B/rubocop"
}

install_phpstan() {
  get phpstan-2.3.7.phar "$(gh_url phpstan/phpstan 2.3.7 phpstan.phar)" \
    && install -m 755 "$C/phpstan-2.3.7.phar" "$B/phpstan"
}

# With the packages the engines crate's tests configure the engines with (typescript-eslint,
# stylelint-config-standard). On macOS they go under Homebrew's prefix, the folder those tests name.
install_npm_tools() {
  prefix=$(npm prefix -g)
  [ "$os" = mac ] && prefix=$(brew --prefix)
  npm install -g --prefix "$prefix" eslint@10.15.0 stylelint@18.1.0 markdownlint-cli2@0.24.2 typescript@7.0.2 \
    typescript-eslint@8.73.0 stylelint-config-standard@41.1.0 || return 1
  bin="$prefix/bin"
  for t in eslint stylelint markdownlint-cli2; do ln -sf "$bin/$t" "$B/$t" || return 1; done
  ln -sf "$(command -v node)" "$B/node" && ln -sf "$(command -v npm)" "$B/npm"
}

cd "$T" || exit 2
install_uv_tools
for step in ast_grep cargo_audit hadolint swiftlint periphery clang_tidy dart pmd detekt rubocop phpstan npm_tools; do
  log "$step"
  "install_$step" || fail "$step"
done
log gitleaks
tarball gitleaks gitleaks/gitleaks v8.30.1 "gitleaks_8.30.1_$(pick linux_x64 darwin_arm64 darwin_x64).tar.gz" gitleaks \
  || fail gitleaks
log vale
tarball vale errata-ai/vale v3.28.1 "vale_3.28.1_$(pick Linux_64-bit macOS_arm64 macOS_64-bit).tar.gz" vale || fail vale
log shellcheck
sc="shellcheck-v0.11.0.$(pick linux.x86_64 darwin.aarch64 darwin.x86_64).tar.xz"
tarball shellcheck koalaman/shellcheck v0.11.0 "$sc" shellcheck-v0.11.0/shellcheck || fail shellcheck
log actionlint
tarball actionlint rhysd/actionlint v1.7.12 "actionlint_1.7.12_$(pick linux_amd64 darwin_arm64 darwin_amd64).tar.gz" \
  actionlint || fail actionlint
log golangci-lint
gl="golangci-lint-2.15.0-$(pick linux-amd64 darwin-arm64 darwin-amd64)"
tarball golangci-lint golangci/golangci-lint v2.15.0 "$gl.tar.gz" "$gl/golangci-lint" || fail golangci-lint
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
[ -d "$HOME/.cargo/advisory-db" ] || { echo "advisory-db MISSING"; failed="$failed advisory-db"; }
[ -z "$failed" ] && exit 0
echo "ci_engines: failed or missing:$failed"
exit 1
