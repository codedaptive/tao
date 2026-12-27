use super::problem_at::problem_at;
use crate::Problem;
use toml::de::DeTable;

pub(crate) fn check_kits_declare_paths(text: &str, root: &DeTable, table: &DeTable, out: &mut Vec<Problem>) -> bool {
    let Some((key, value)) = table.iter().find(|(key, _)| key.get_ref() == "kits") else {
        return false;
    };
    let Some(items) = value.get_ref().as_array() else {
        return false;
    };
    let Some(kits) = root.get("kits").and_then(|value| value.get_ref().as_table()) else {
        return false;
    };
    let mut names = items.iter().filter_map(|item| item.get_ref().as_str()).peekable();
    if names.peek().is_none() || !names.all(|name| declares_no_paths(kits, name)) {
        return false;
    }
    let owner = table
        .get("id")
        .and_then(|value| value.get_ref().as_str())
        .map_or_else(|| "[[rule]]".to_string(), |id| format!("rule \"{id}\""));
    out.push(problem_at(
        text,
        key.span().start,
        format!("{owner} is limited to kits that declare no paths, so it checks nothing"),
        &format!("Give one of its kits paths, or remove `kits` from {owner}."),
    ));
    true
}

fn declares_no_paths(kits: &DeTable, name: &str) -> bool {
    let Some(kit) = kits.get(name).and_then(|value| value.get_ref().as_table()) else {
        return false;
    };
    match kit.get("paths") {
        None => true,
        Some(paths) => paths.get_ref().as_array().is_some_and(|items| items.is_empty()),
    }
}
