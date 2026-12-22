use regex::{Regex, RegexBuilder};

pub(crate) fn line_refs_pattern(extensions: &[String]) -> Regex {
    let choices = extensions.iter().map(|ext| regex::escape(ext)).collect::<Vec<_>>().join("|");
    RegexBuilder::new(&format!(
        r"(?:^|[^A-Za-z0-9_./+-])([A-Za-z0-9_./+-]+\.(?:{choices})):([0-9]+)(?:-([0-9]+))?"
    ))
    .size_limit(usize::MAX)
    .build()
    .unwrap_or_else(|err| unreachable!("fixed line reference pattern: {err}"))
}
