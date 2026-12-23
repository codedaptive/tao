use ports::FileError;

pub(crate) fn opened_append_refusal(
    regular: bool,
    looked: Option<(u64, u64)>,
    opened: Option<(u64, u64)>,
) -> Result<(), FileError> {
    if !regular {
        return Err(FileError::NotAFile);
    }
    if looked.zip(opened).is_some_and(|(before, after)| before != after) {
        return Err(FileError::Changed);
    }
    Ok(())
}
