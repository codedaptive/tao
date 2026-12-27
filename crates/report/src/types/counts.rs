use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub findings: usize,
    pub errors: usize,
    pub warnings: usize,
    pub quality: usize,
    pub security: usize,
    pub silenced: usize,
    pub not_available: usize,
    pub failed: usize,
    pub skipped: usize,
    pub not_applicable: usize,
    pub covers_nothing: usize,
    pub expired: usize,
    pub unverified: usize,
    pub uncertain: usize,
}
