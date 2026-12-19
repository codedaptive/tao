// codechi:test zut
use super::added_lines::added_lines;

#[test]
fn maps_added_lines() {
    for (input, expected) in [
        (
            ccvcslib::AddedLines { path: "a".into(), lines: vec![] },
            ports::AddedLines { path: "a".into(), lines: vec![] },
        ),
        (
            ccvcslib::AddedLines {
                path: "b".into(),
                lines: vec![ccvcslib::LineRange { start: 1, end: 3 }, ccvcslib::LineRange { start: 8, end: 9 }],
            },
            ports::AddedLines {
                path: "b".into(),
                lines: vec![ports::LineRange { start: 1, end: 3 }, ports::LineRange { start: 8, end: 9 }],
            },
        ),
    ] {
        assert_eq!(added_lines(input), expected);
    }
}
