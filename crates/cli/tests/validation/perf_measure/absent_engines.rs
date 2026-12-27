pub fn absent_engines(expected: &[&str], wrapped: &[String]) -> Vec<String> {
    expected
        .iter()
        .copied()
        .filter(|&name| !wrapped.iter().any(|p| p == name))
        .map(str::to_owned)
        .collect()
}
