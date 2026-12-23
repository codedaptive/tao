pub(crate) fn answered_chars<'a>(records: impl IntoIterator<Item = (&'a str, Option<bool>)>) -> usize {
    let mut total = 0;
    for (text, answered) in records {
        match answered {
            Some(true) => total += text.chars().count(),
            Some(false) => continue,
            None => return total,
        }
    }
    total
}
