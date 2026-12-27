use super::bool_value::bool_value;
use super::problem_at::problem_at;
use super::wrong_type::wrong_type;
use crate::Problem;
use toml::de::DeTable;

const USER_CONFIG_SETTINGS: [&str; 3] =
    ["records_through_links", "install_record_through_links", "config_through_link"];

pub(crate) fn read_refusal_overrides(text: &str, root: &DeTable, out: &mut Vec<Problem>) {
    let Some(value) = root.get("refusal_overrides") else {
        return;
    };
    let Some(table) = value.get_ref().as_table() else {
        out.push(wrong_type(text, "refusal_overrides", value, "a table of refusal settings"));
        return;
    };
    for (key, _) in table.iter() {
        let name: &str = key.get_ref();
        if USER_CONFIG_SETTINGS.contains(&name) {
            out.push(problem_at(
                text,
                key.span().start,
                format!("`{name}` guards the user's home folder, so a rule file cannot set it"),
                "Set it under [refusal_overrides] in your own ~/.config/cctao/config.toml, or remove it here.",
            ));
        } else {
            out.push(problem_at(
                text,
                key.span().start,
                format!("unknown key `{name}` in [refusal_overrides]"),
                "Remove it.",
            ));
        }
        bool_value(text, table, name, out);
    }
}
