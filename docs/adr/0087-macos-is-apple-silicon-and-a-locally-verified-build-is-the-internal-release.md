# 0087. macOS is Apple Silicon only, and a locally verified build is the internal release

- Date: 2026-12-23
- Decided by: Bob, through creator #13700, #13702 and #13696 (2026-12-23). The designer wrote the spec text while Bob
  was away (Director-Tao #13706, Orc-Tao #13712, Backporter #13701).
- Spec change: SPEC-platforms.
  - A new section, Targets. macOS is `aarch64-apple-darwin` only, with no build, check, notarization, retry or
    archive for `x86_64-apple-darwin`. install.sh refuses an Intel Mac for every version before it downloads
    anything. Published releases keep their assets and tags. Linux and Windows, x86_64 and arm64, are unchanged.
  - Release gains two bullets:
    - Internal use comes from a build verified on this Mac at the tagged revision: built there, `make accept` green
      and the applicable make tests passing, and `cctao --version` naming the version and revision. The installed
      revision is reported apart from public assets.
    - GitHub publication waits for Bob, with no retries.
  - The README and install.sh claim no unpublished asset.

## What a user sees
- On an Intel Mac, install.sh stops before it downloads anything, and says cctao runs on Apple Silicon Macs only.
- On an Apple Silicon Mac, Linux or Windows, nothing changes.

## Why
- **Bob retired Intel macOS across Code Chi.** creator #13702: "macOS targets Apple Silicon arm64 only. Drop Intel Mac
  builds, checks, retries and required artifacts from current plans ... Preserve Linux and Windows x86_64 and all other
  supported targets. Keep historical releases and existing tags intact." The spec named no architecture, so the
  targets are written down here.
- **install.sh refuses every version.** `CCTAO_VERSION` can name a release up to v1.1.1 that has an Intel archive.
  Installing it would put an unsupported build on an unsupported machine, against "drop ... installer selection". The
  archives stay on their release pages for anyone who takes one by hand.
- **Local builds govern internal use.** creator #13702: "Local verified builds govern internal use. No external
  release." creator #13696: verify that the exact revision builds locally and passes the applicable make tests and
  smoke checks; report the local version, the evidence and the installed revision apart from public assets; defer
  further GitHub retries. GitHub's macOS runners starved, so v1.2.0's release page never published.

## Version
- Dropping a supported platform is not a bug fix. It rides the next 1.x.0 under global rule 17, never a 1.x.y patch.

## Not chosen
- **Refusing an Intel Mac only for versions after v1.1.1:** the installer would still choose an Intel build, which
  Bob dropped.
- **Waiting for GitHub before internal use:** Bob ruled that internal use does not wait for GitHub runners.
