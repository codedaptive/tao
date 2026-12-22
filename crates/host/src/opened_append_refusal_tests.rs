// codechi:test zut
use crate::opened_append_refusal::opened_append_refusal;
use ports::FileError;

#[test]
fn opened_append_refusal_cases() {
    let original = Some((1, 2));
    let replacement = Some((1, 3));
    for (regular, looked, opened, expected) in [
        (true, original, original, Ok(())),
        (true, original, replacement, Err(FileError::Changed)),
        (false, original, replacement, Err(FileError::NotAFile)),
        (true, None, original, Ok(())),
        (true, None, None, Ok(())),
    ] {
        assert_eq!(opened_append_refusal(regular, looked, opened), expected, "{regular} {looked:?} {opened:?}");
    }
}
