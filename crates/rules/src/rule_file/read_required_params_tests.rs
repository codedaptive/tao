// codechi:test zut

use super::param_type::ParamType;
use super::read_required_params::read_required_params;
use crate::Problem;
use toml::de::DeTable;

/// The `Problem` at line 1, column `col`.
fn at(col: usize, what: &str, fix: &str) -> Problem {
    Problem { line: 1, col, what: what.to_string(), fix: fix.to_string() }
}

#[test]
fn required_params_are_read_with_their_types_and_each_bad_one_is_its_problem() {
    let expected_fix = "Write `required_params` as an array of param names or { name, type } tables.";
    let untyped = |name: &str| (name.to_string(), None);
    let typed = |name: &str, ty| (name.to_string(), Some(ty));
    let rows: Vec<(&str, Vec<(String, Option<ParamType>)>, Vec<Problem>)> = vec![
        ("required_params = [\"a\", \"b\"]\n", vec![untyped("a"), untyped("b")], vec![]),
        (
            "required_params = [{ name = \"own_package\", type = \"strings\" }, { name = \"x\", type = \"string\" }]\n",
            vec![typed("own_package", ParamType::Strings), typed("x", ParamType::String)],
            vec![],
        ),
        (
            "required_params = [{ name = \"p\", type = \"int\" }]\n",
            vec![],
            vec![at(
                41,
                "unknown param type \"int\" for required param \"p\"",
                "Write type = \"string\" or type = \"strings\".",
            )],
        ),
        (
            "required_params = [\"a\", 3]\n",
            vec![untyped("a")],
            vec![at(
                25,
                "`required_params` must be an array of param names or { name, type } tables, not integer",
                expected_fix,
            )],
        ),
        (
            "required_params = \"a\"\n",
            vec![],
            vec![at(
                19,
                "`required_params` must be an array of param names or { name, type } tables, not string",
                expected_fix,
            )],
        ),
        (
            "required_params = [{ type = \"strings\" }]",
            vec![],
            vec![at(20, "required_params is missing `name`", "Add `name = \"...\"` to this required_params.")],
        ),
        (
            "required_params = [{ name = \"p\" }]",
            vec![],
            vec![at(20, "required_params is missing `type`", "Add `type = \"...\"` to this required_params.")],
        ),
        (
            "required_params = [{ name = \"p\", type = \"strings\", zz = 1 }]",
            vec![],
            vec![at(52, "unknown key `zz` in required_params", "Remove it, or use one of: name, type.")],
        ),
        (
            "required_params = [{ name = 1, type = \"strings\" }]",
            vec![],
            vec![at(29, "`name` must be a string, not integer", "Write `name` as a string.")],
        ),
        (
            "required_params = [{ name = \"p\", type = 1 }]",
            vec![],
            vec![at(41, "`type` must be a string, not integer", "Write `type` as a string.")],
        ),
        ("x = 1\n", vec![], vec![]),
    ];
    for (text, params, problems) in rows {
        let doc = DeTable::parse(text).unwrap();
        let mut out = Vec::new();
        assert_eq!(read_required_params(text, doc.get_ref(), &mut out), params, "{text}");
        assert_eq!(out, problems, "{text}");
    }
}
