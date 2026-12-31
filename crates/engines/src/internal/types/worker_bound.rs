#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerBound {
    Limit(usize),
    Unbounded(String),
}
