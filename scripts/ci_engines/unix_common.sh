# unix_common.sh: the helpers every engine family uses; ci_engines_unix.sh sources it first. Reads the entry's os,
# arm, B, C and T, and adds to its failed.
# shellcheck shell=bash
# os and arm are set by the entry before it sources this file.
# shellcheck disable=SC2154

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

# tarball <name> <repo> <tag> <asset> <member>: a program from a .tar.gz or .tar.xz release.
tarball() {
  get "$4" "$(gh_url "$2" "$3" "$4")" && fresh "$T/$1" && tar -xf "$C/$4" -C "$T/$1" \
    && install -m 755 "$T/$1/$5" "$B/$1"
}

# wrap <name> <launcher>: a script that runs a Java launcher with the JAVA_HOME in effect now, since the tests run
# cctao with an environment that has no JAVA_HOME.
wrap() {
  printf '#!/bin/sh\nexport JAVA_HOME="%s"\nexec "%s" "$@"\n' "${JAVA_HOME:?JAVA_HOME is not set}" "$2" > "$B/$1" \
    && chmod 755 "$B/$1"
}
