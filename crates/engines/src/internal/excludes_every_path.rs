pub(crate) fn excludes_every_path(rule: &rules::Rule) -> bool {
    rule.exclude.iter().any(|glob| {
        glob.strip_suffix("/*").unwrap_or(glob).split('/').all(|part| part == "**")
    })
}
