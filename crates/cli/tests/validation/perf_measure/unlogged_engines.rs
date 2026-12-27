pub fn unlogged_engines(expected: &[&str], logged: &[String]) -> Vec<String> {
    expected
        .iter()
        .copied()
        .filter(|&name| !logged.iter().any(|p| p == name))
        .map(str::to_owned)
        .collect()
}
