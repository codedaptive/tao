// codechi:test rit
//! Unit test for rule_params.rs: a rule's params table becomes one JSON object, each value in its JSON form.

use super::{rule_params, GIT};
use rules::RuleFile;
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn a_params_table_becomes_one_json_object() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"git\"\ncheck = \"co_change\"\nfix = \"f\"\nparams = { changed = [\"src/**\"], with = [\"docs/a.md\", \"docs/b.md\"], floor = 40, max_ratio = 1.5 }\n";
    let rule = RuleFile::parse(text, Path::new("/no/such/engines-zut-git-folder")).unwrap().rules.remove(0);
    let got = rule_params(&GIT, &rule).map(Value::Object);
    let want = json!({"changed": ["src/**"], "with": ["docs/a.md", "docs/b.md"], "floor": 40, "max_ratio": 1.5});
    assert_eq!(got, Ok(want));
}
