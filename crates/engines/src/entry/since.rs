use super::Uses;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Since {
    pub what: &'static str,
    pub version: &'static str,
    pub uses: Uses,
}
