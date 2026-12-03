# unix_releases.sh: the engines published as prebuilt release binaries (ast-grep, cargo-audit, hadolint, gitleaks,
# vale, shellcheck, actionlint, golangci-lint); ci_engines_unix.sh sources it. Reads the entry's os, arm, B, C and T.
# shellcheck shell=bash
# The install_* steps are called by name from the entry's loop.
# shellcheck disable=SC2329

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

install_hadolint() {
  a="hadolint-$(pick linux-x86_64 macos-arm64 macos-x86_64)"
  get "$a-2.15.1" "$(gh_url hadolint/hadolint v2.15.1 "$a")" && install -m 755 "$C/$a-2.15.1" "$B/hadolint"
}

install_gitleaks() {
  tarball gitleaks gitleaks/gitleaks v8.30.1 "gitleaks_8.30.1_$(pick linux_x64 darwin_arm64 darwin_x64).tar.gz" gitleaks
}

install_vale() {
  tarball vale errata-ai/vale v3.28.1 "vale_3.28.1_$(pick Linux_64-bit macOS_arm64 macOS_64-bit).tar.gz" vale
}

install_shellcheck() {
  a="shellcheck-v0.11.0.$(pick linux.x86_64 darwin.aarch64 darwin.x86_64).tar.xz"
  tarball shellcheck koalaman/shellcheck v0.11.0 "$a" shellcheck-v0.11.0/shellcheck
}

install_actionlint() {
  tarball actionlint rhysd/actionlint v1.7.12 "actionlint_1.7.12_$(pick linux_amd64 darwin_arm64 darwin_amd64).tar.gz" \
    actionlint
}

install_golangci_lint() {
  a="golangci-lint-2.15.0-$(pick linux-amd64 darwin-arm64 darwin-amd64)"
  tarball golangci-lint golangci/golangci-lint v2.15.0 "$a.tar.gz" "$a/golangci-lint"
}
