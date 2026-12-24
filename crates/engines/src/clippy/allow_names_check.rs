pub(crate) fn allow_names_check(check: &str, params: &toml::Table) -> Option<String> {
    if check == "warnings" {
        return None;
    }
    let own = check.replace('-', "_");
    let allows = params.get("allow")?.as_array()?;
    let item = allows.iter().filter_map(toml::Value::as_str).find(|item| item.replace('-', "_") == own)?;
    Some(format!(
        "clippy param `allow` names the rule's own check `{check}` (as `{item}`): cctao runs the check with --force-warn, which no allow undoes; except a finding with an exception in the rule file, which every report counts"
    ))
}
