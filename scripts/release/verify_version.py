#!/usr/bin/env python3
"""Release version gate: the workspace version must equal the release tag.

The authoritative version is `version` under [workspace.package] in the root Cargo.toml.

  python3 scripts/release/verify_version.py            # print the workspace version
  python3 scripts/release/verify_version.py 1.2.0      # exit 1 unless it equals 1.2.0
  python3 scripts/release/verify_version.py 1.2.0-rc1  # a qualifier is part of the version

Pass the version without the leading `v` of the tag. No dependencies beyond the standard library.
"""
from __future__ import annotations

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def workspace_version(text: str) -> str | None:
    try:
        document = tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        return None
    workspace = document.get("workspace")
    package = workspace.get("package") if isinstance(workspace, dict) else None
    version = package.get("version") if isinstance(package, dict) else None
    return version if isinstance(version, str) and version else None


def main(argv: list[str]) -> int:
    if len(argv) > 2:
        print("usage: verify_version.py [version]", file=sys.stderr)
        return 2
    found = workspace_version((ROOT / "Cargo.toml").read_text())
    if found is None:
        print("version-verify: FAIL: no version under [workspace.package] in Cargo.toml")
        return 1
    if len(argv) == 1:
        print(found)
        return 0
    if found != argv[1]:
        print(f"version-verify: FAIL: Cargo.toml [workspace.package] version is {found}, the tag is {argv[1]}")
        return 1
    print(f"version-verify: OK ({found})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
