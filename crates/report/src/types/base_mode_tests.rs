// codechi:test zit
use crate::{test_json::to_json, BaseMode};

#[test]
fn base_modes_serialize_as_snake_case() {
    for (mode, expected) in [(BaseMode::Compare, "\"compare\""), (BaseMode::AddedLines, "\"added_lines\"")] {
        assert_eq!(to_json(&mode), expected, "{mode:?}");
    }
}
