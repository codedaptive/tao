pub struct PerfLine {
    pub fixture: String,
    pub cctao_version: String,
    pub commit: String,
    pub runs: usize,
    pub wall_ms: f64,
    pub own_ms: f64,
    pub engines_ms: f64,
    pub engines: Vec<String>,
    pub exits: Vec<i32>,
}
