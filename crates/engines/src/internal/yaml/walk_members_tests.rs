// codechi:test zut
use super::walk::Walk;
use super::{YamlEntry, YamlValue};
use saphyr_parser::{Event, Parser};

#[test]
fn entry_limit_includes_root_and_is_checked_before_collection_end() {
    for (count, accepted) in [(100_000, true), (100_001, false)] {
        let mut walk = Walk {
            parser: Parser::new_from_str("[]"),
            anchors: Default::default(),
            entries: vec![YamlEntry { path: vec![], item: false, line: 1, value: YamlValue::Nested }; count],
        };
        assert_eq!(walk.next().unwrap().0, Event::StreamStart);
        assert!(matches!(walk.next().unwrap().0, Event::DocumentStart(_)));
        assert!(matches!(walk.next().unwrap().0, Event::SequenceStart(..)));
        let result = walk.members(&[], false, 1);
        if accepted {
            assert_eq!(result, Ok(()));
            assert_eq!(walk.entries.len(), 100_000);
        } else {
            assert!(result.unwrap_err().starts_with("line 1: more than 100000 YAML entries"));
        }
    }
}
