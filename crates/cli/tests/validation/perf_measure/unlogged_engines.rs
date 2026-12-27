pub fn unlogged_engines(expected: &[&str], wrapped: &[String], logged: &[String]) -> Vec<String> {
    expected
        .iter()
        .copied()
        .filter(|&name| wrapped.iter().any(|p| p == name) && !logged.iter().any(|p| p == name))
        .map(str::to_owned)
        .collect()
}
