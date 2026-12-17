// codechi:test zut
use super::walk::Walk;
use saphyr_parser::{Event, Parser, Span};

#[test]
fn exhausted_parser_returns_stream_end_with_default_span() {
    let mut walk = Walk { parser: Parser::new_from_str(""), anchors: Default::default(), entries: vec![] };
    assert_eq!(walk.next().unwrap().0, Event::StreamStart);
    assert_eq!(walk.next().unwrap().0, Event::StreamEnd);
    assert_eq!(walk.next().unwrap(), (Event::StreamEnd, Span::default()));
}
