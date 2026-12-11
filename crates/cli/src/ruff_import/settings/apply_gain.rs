//! `apply_gain`: an existing rule's gained params and `config` written into the rule file's lines.
//! Covered by import_rule_text_tests.rs (through import_rule_text).

use toml::Value;

use super::append_block::append_block;
use super::find_table::find_table;
use super::glob_table_text::glob_table_text;
use super::list_text::list_text;
use super::params_lines::params_lines;
use super::push_new::push_new;
use super::put_config::put_config;
use super::put_param::put_param;
use super::rule_gain::RuleGain;
use super::string_list::string_list;
use super::toml_string::toml_string;

/// Writes `gain` into `lines`: into the `[[rule]]` whose `id` is the gain's id, or for a baseline set's rule the
/// `[[override]]` whose `rule` is; a set's rule with no override gets one appended. The gain's `config` line goes in
/// first, after the table's last key line (`put_config`), so a `params.` line the table lacks follows it. Each param
/// is the union of what the table has and what the gain adds, existing entries first (per glob for
/// `per_file_ignores`). Each line set or table appended goes to `added`.
pub(super) fn apply_gain(
    lines: &mut Vec<String>,
    gain: &RuleGain,
    eol: &str,
    added: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let (kind, key) = if gain.from_set { ("override", "rule") } else { ("rule", "id") };
    let Some(start) = find_table(lines, kind, key, &gain.id) else {
        if !gain.from_set {
            return Err(format!("the rule file has no [[rule]] with id \"{}\".", gain.id));
        }
        let mut block = vec!["[[override]]".to_string(), format!("rule = {}", toml_string(&gain.id))];
        block.extend(params_lines("params.", &gain.ignore, &gain.per_file_ignores));
        added.push((format!("override of {}", gain.id), block.join("\n")));
        append_block(lines, &block, eol);
        return Ok(());
    };
    if let Some(config) = &gain.config {
        added.push((format!("config of {}", gain.id), put_config(lines, start, config, eol)));
    }
    let what = if gain.from_set { format!("the [[override]] of {}", gain.id) } else { format!("rule {}", gain.id) };
    let not_list = |param: &str| format!("{what}: params.{param} is not a list of strings.");
    let mut set = |param: &str, value_text: &dyn Fn(Option<&Value>) -> Result<String, String>| {
        let line = put_param(lines, (start, kind, &what), param, value_text, eol)?;
        added.push((format!("params of {}", gain.id), line));
        Ok::<(), String>(())
    };
    if !gain.ignore.is_empty() {
        set("ignore", &|old| {
            let mut codes = old.map_or(Some(Vec::new()), string_list).ok_or_else(|| not_list("ignore"))?;
            push_new(&mut codes, gain.ignore.iter().cloned());
            Ok(list_text(&codes))
        })?;
    }
    if !gain.per_file_ignores.is_empty() {
        set("per_file_ignores", &|old| {
            let wrong = || format!("{what}: params.per_file_ignores is not a table of lists of strings.");
            let old = old.map_or(Some(toml::Table::new()), |v| v.as_table().cloned()).ok_or_else(wrong)?;
            let mut globs = Vec::new();
            for (glob, codes) in &old {
                globs.push((glob.clone(), string_list(codes).ok_or_else(wrong)?));
            }
            for (glob, codes) in &gain.per_file_ignores {
                match globs.iter_mut().find(|(have, _)| have == glob) {
                    Some((_, have)) => push_new(have, codes.iter().cloned()),
                    None => globs.push((glob.clone(), codes.clone())),
                }
            }
            Ok(glob_table_text(globs.iter().map(|(glob, codes)| (glob, codes))))
        })?;
    }
    Ok(())
}
