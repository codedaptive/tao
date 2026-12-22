// codechi:test zut
//! Unit tests for compile_database.rs: only an entry whose last part is exactly one of the two database names is one.

use crate::compile_database::compile_database;

#[test]
fn a_compile_database_entry_is_written_in() {
    let cases = [
        ("compile_commands.json", true),
        ("compile_flags.txt", true),
        ("build/compile_commands.json", true),
        ("a/b/compile_flags.txt", true),
        ("build", false),
        ("xcompile_commands.json", false),
        ("compile_commands.json.bak", false),
        ("compile_flags.txt.old", false),
        ("compile_commands.json/inner", false),
        ("Cargo.lock", false),
    ];
    for (entry, want) in cases {
        assert_eq!(compile_database(entry), want, "{entry}");
    }
}
