#!/bin/sh
set -u

root=$(git rev-parse --show-toplevel 2>/dev/null) || {
  printf '%s\n' "tingclean: not inside a git checkout; nothing to clean"
  exit 0
}
git_dir=$(git -C "$root" rev-parse --path-format=absolute --git-dir)
common_dir=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir)
if [ "$git_dir" = "$common_dir" ]; then
  printf '%s\n' "tingclean: $root is the shared checkout; its Ting index is kept"
  exit 0
fi

index="$root/.ccting"
if [ -L "$index" ]; then
  printf '%s\n' "tingclean: $index is a link, not this checkout's own index; left as it is"
  exit 1
fi

if ! command -v ccting >/dev/null 2>&1; then
  if [ -d "$index" ]; then
    printf '%s\n' "tingclean: ccting is not installed, so $index cannot be closed; left as it is"
    exit 1
  fi
  printf '%s\n' "tingclean: $root has no Ting index; 0 bytes reclaimed"
  exit 0
fi

ccting project unpin "$root" >/dev/null 2>&1 || true
ccting project remove "$root" >/dev/null 2>&1 || true

if [ ! -d "$index" ]; then
  printf '%s\n' "tingclean: $root has no Ting index; 0 bytes reclaimed"
  exit 0
fi

bytes=$(find "$index" -type f -exec cat {} + | wc -c | tr -d ' ')
if ! ccting uninit --force "$root" >/dev/null 2>&1; then
  printf '%s\n' "tingclean: ccting uninit failed for $root; $index left as it is"
  exit 1
fi
if [ -e "$index" ]; then
  printf '%s\n' "tingclean: $index is still there after ccting uninit"
  exit 1
fi
printf '%s\n' "tingclean: removed $index; $bytes bytes reclaimed"
