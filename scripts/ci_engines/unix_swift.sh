# unix_swift.sh: the Swift engines (SwiftLint, Periphery); ci_engines_unix.sh sources it. Reads the entry's os, arm,
# B, O, C and T.
# shellcheck shell=bash
# os and arm are set by the entry before it sources this file.
# shellcheck disable=SC2154
# The install_* steps are called by name from the entry's loop.
# shellcheck disable=SC2329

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
