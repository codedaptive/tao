// codechi:test zut
use super::walk::Walk;
use saphyr_parser::{Event, Parser, Span};

#[test]
fn collection_end_cannot_start_a_node() {
    let mut walk = Walk { parser: Parser::new_from_str(""), anchors: Default::default(), entries: vec![] };
    let error = walk.node((Event::MappingEnd, Span::default()), &[], false, None, 0).unwrap_err();
    assert!(error.contains("MappingEnd"));
    assert!(walk.entries.is_empty());
}
