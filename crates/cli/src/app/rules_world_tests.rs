//! RulesWorld is plain data with no behaviour of its own; RulesWorld::real's disk and git seams are tested in
//! tests/world/rules_world_real.rs and tests/world/rules_loosened_real.rs (RIT, and ZIT where a case reaches no lower
//! kit), its commit seams and `now_bytes` in tests/world/approvals_real.rs (ZIT), its availability seam
//! (`availability_at`) in integration/availability_at_tests.rs and end to end in tests/world/local_eslint_real.rs, its
//! no_file_rules seam through the binary in tests/world/rules_not_applicable_real.rs (ZIT), its ruff_project_rule seam
//! (`engines::ruff::ruff_project_rule`) in engines' ruff/integration/ruff_project_rule_tests.rs. Its version seam
//! (`version_at`) reads the real disk and PATH, so it has no ZUT; its binary-level proof is a cli->engines RIT,
//! Nagatha's to write. Its `now` reads the real clock, so no test asserts its value.
