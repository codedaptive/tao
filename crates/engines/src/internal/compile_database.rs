//! `compile_database`: whether a head entry is a compile database, written into the base copy rather than linked.

/// True when the entry's last `/`-separated part is exactly `compile_commands.json` or `compile_flags.txt`, the two
/// files clang-tidy reads a compile database from. A link to the head's database would have the base run compile
/// against the head's paths, so such an entry is written into the base copy with its paths moved under the copy.
pub(crate) fn compile_database(entry: &str) -> bool {
    matches!(entry.rsplit('/').next(), Some("compile_commands.json" | "compile_flags.txt"))
}
