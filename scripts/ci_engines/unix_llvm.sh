# unix_llvm.sh: clang-tidy, from LLVM's own Linux archive or Homebrew's llvm bottle on macOS, both at LLVM_VERSION;
# ci_engines_unix.sh sources it. Reads the entry's os, arm, B, O, C and T.
# shellcheck shell=bash
# os and arm are set by the entry before it sources this file.
# shellcheck disable=SC2154
# The install_* steps are called by name from the entry's loop.
# shellcheck disable=SC2329

LLVM_VERSION=23.1.6

# clang-tidy alone, with lib/ (its builtin headers under lib/clang, and any shared library it links), from LLVM's
# 2 GB Linux archive; the cache keeps the extracted pieces, not the archive. macOS has no LLVM release for this
# version: Homebrew's llvm bottle of it.
install_clang_tidy() {
  if [ "$os" = mac ]; then
    install_clang_tidy_mac
    return
  fi
  piece="$C/llvm-$LLVM_VERSION-clang-tidy.tar"
  if [ ! -s "$piece" ]; then
    curl -fsSL --retry 3 -o "$T/llvm.tar.xz" \
      "$(gh_url llvm/llvm-project "llvmorg-$LLVM_VERSION" "LLVM-$LLVM_VERSION-Linux-X64.tar.xz")" || return 1
    fresh "$T/llvm" && tar -xJf "$T/llvm.tar.xz" -C "$T/llvm" --strip-components=1 --wildcards \
      '*/bin/clang-tidy' '*/lib/clang/*' '*/lib/lib*.so*' || return 1
    rm -f "$T/llvm.tar.xz"
    tar -cf "$piece.part" -C "$T/llvm" . && mv "$piece.part" "$piece" || return 1
  fi
  fresh "$O/llvm" && tar -xf "$piece" -C "$O/llvm" && ln -sf "$O/llvm/bin/clang-tidy" "$B/clang-tidy"
}

# Homebrew's llvm bottle for LLVM_VERSION, fetched from ghcr.io by its content digest, so the version cannot move
# with the formula. The digests are the manifest's sh.brew.bottle.digest for each tag of that version: a new
# LLVM_VERSION needs new digests. Homebrew bottles llvm for Apple silicon only on these macOS releases.
install_clang_tidy_mac() {
  [ "$arm" = 1 ] || { echo "clang-tidy: no llvm $LLVM_VERSION bottle is pinned for Intel macOS"; return 1; }
  release=$(sw_vers -productVersion)
  case "${release%%.*}" in
    15) tag=arm64_sequoia; sum=8a7215262526c9d76c252136eeb4b972ffd93fa6aa1820a5cd16d21cf1362ad8 ;;
    26) tag=arm64_tahoe; sum=e8479b14cf92f2c1092ef31531a89b8c9b88e97207e3b80e330f2037e594963b ;;
    27) tag=arm64_golden_gate; sum=a649443f745f103eeb1b3c59255bf9dcefd7287ec91ce45afcadc2976ca8541e ;;
    *) echo "clang-tidy: no llvm $LLVM_VERSION bottle is pinned for macOS $release"; return 1 ;;
  esac
  # brew reads the version and the tag from this file name.
  bottle="$C/llvm--$LLVM_VERSION.$tag.bottle.tar.gz"
  if [ ! -s "$bottle" ]; then
    tok=$(curl -fsSL --retry 3 "https://ghcr.io/token?scope=repository:homebrew/core/llvm:pull" \
      | sed -n 's/.*"token" *: *"\([^"]*\)".*/\1/p')
    [ -n "$tok" ] || { echo "clang-tidy: ghcr.io gave no token"; return 1; }
    curl -fsSL --retry 3 -H "Authorization: Bearer $tok" -o "$bottle.part" \
      "https://ghcr.io/v2/homebrew/core/llvm/blobs/sha256:$sum" && mv "$bottle.part" "$bottle" || return 1
  fi
  # Checked on every run, the cached file too.
  if [ "$(shasum -a 256 "$bottle" | cut -d' ' -f1)" != "$sum" ]; then
    echo "clang-tidy: $bottle is not sha256 $sum; removed"
    rm -f "$bottle"
    return 1
  fi
  HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_CLEANUP=1 brew install "$bottle" || return 1
  # The cellar's own version folder, not brew --prefix llvm, which could name another version the image has.
  ln -sf "$(brew --cellar llvm)/$LLVM_VERSION/bin/clang-tidy" "$B/clang-tidy" || return 1
  "$B/clang-tidy" --version | grep -q "version ${LLVM_VERSION%.*}\." \
    || { echo "clang-tidy: $B/clang-tidy is not LLVM ${LLVM_VERSION%.*}"; return 1; }
}
