//! `layers_refusal`: why cctao refuses a layers engine's check, if it does.

/// None for `layers`, the one check both layers engines have; any other check is refused naming `engine`, so a
/// misspelt check fails before anything runs rather than reading clean.
pub(crate) fn layers_refusal(engine: &str, check: &str) -> Option<String> {
    if check == "layers" {
        return None;
    }
    Some(format!("{engine} has one check, layers"))
}
