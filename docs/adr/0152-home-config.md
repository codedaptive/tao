# 0152. Tao's home config moves only on request

- Date: 2026-12-29
- Decided by: Bob through creator (#19226, #19238), applied to Tao by Designer-Tao (#19235, #19256–57).
- Spec change: SPEC-cli, Home config and the state switch; SPEC-platforms, Names and folders; SPEC-savings,
  SPEC-report and SPEC-rules for the paths a user sees; SPEC-rename and SPEC-moot for their config references.

## What changes

Tao uses `ccutillib`'s `config-file` feature for `~/.code-chi/cctao.toml`. It reads `~/.config/cctao/config.toml`
only when the new file is absent. `cctao state on` and `off` edit the selected file, creating the new one only
when neither exists. Only `cctao config relocate` moves the legacy file, byte for byte, to an unoccupied name.

## Why

A shared location makes personal settings easier to find. Reading a repository must not reorganize a user's
home. Creating a new file just to switch recording would hide the user's other settings in the legacy file.
Merging files or falling back on a bad file could silently restore permissions the user did not select. Tao
therefore checks trust on the file it uses and shows how to find that file even when a link points elsewhere.

## What stays put

`settings_win` decides how project and rule settings interact. It belongs to repository policy, not personal
preferences. The rule file still cannot grant home permissions. This change adds no settings, moves no state
records and changes no JSON shape, engine configuration or rule-file lookup.
