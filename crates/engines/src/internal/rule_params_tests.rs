// codechi:test zut
use crate::rule_params::rule_params;
use rules::RuleFile;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn a_params_table_becomes_one_json_object() {
    let rows = [
        ("{}", json!({})),
        (
            r#"{ changed = ["src/**"], with = ["docs/a.md", "docs/b.md"], floor = 40, max_ratio = 1.5 }"#,
            json!({"changed": ["src/**"], "with": ["docs/a.md", "docs/b.md"], "floor": 40, "max_ratio": 1.5}),
        ),
    ];
    for (params, want) in rows {
        let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"co_change\"\nfix = \"f\"\nparams = {params}\n");
        let rule = RuleFile::parse(&text, Path::new("/no/such/engines-zut-git-folder")).unwrap().rules.remove(0);
        assert_eq!(Value::Object(rule_params(&rule)), want, "{params}");
    }
}
