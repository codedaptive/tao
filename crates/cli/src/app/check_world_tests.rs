//! CheckWorld is plain data with no behaviour of its own; CheckWorld::real's wiring of its git, disk, engine and
//! report seams is tested in tests/world/check_world_real.rs (integration test, and integration test where a case reaches no impure lower-kit
//! code), and of its ruff settings seams (`ruff_project_rule`, `ruff_not_read`, `silenced_by_settings`) in
//! tests/world/ruff_settings_proof_real.rs. Its `home`, `now` and `env` read the real environment and clock, so no
//! test asserts their values.
