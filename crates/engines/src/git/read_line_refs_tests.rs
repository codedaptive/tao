// codechi:test zut
use super::read_line_refs;
use crate::ParamError;
use serde_json::json;

#[test]
fn validates_list_shape_before_extensions_in_order() {
    let list = "must be a non-empty list of file extensions without the dot";
    for (given, expected) in [
        (json!({}), Err("a git rule needs it")),
        (json!({"extensions": "rs"}), Err(list)),
        (json!({"extensions": []}), Err(list)),
        (json!({"extensions": ["", 3]}), Err(list)),
        (json!({"extensions": ["rs", "", ".a"]}), Err("an extension is empty")),
        (json!({"extensions": [".rs", ""]}), Err("extension `.rs` starts or ends with .")),
        (json!({"extensions": ["rs."]}), Err("extension `rs.` starts or ends with .")),
        (json!({"extensions": [".é/"]}), Err("extension `.é/` holds `é`, which is not a letter, a digit, _, +, - or .")),
        (json!({"extensions": ["d.ts", "c++", "tar-gz", "x_y", "RS", "7"], "other": 0}),
            Ok(["d.ts", "c++", "tar-gz", "x_y", "RS", "7"])),
    ] {
        let want = expected.map(|items| items.map(String::from).to_vec())
            .map_err(|why| ParamError::Bad { name: "extensions".into(), why: why.into() });
        assert_eq!(read_line_refs(given.as_object().unwrap()), want, "{given}");
    }
}
