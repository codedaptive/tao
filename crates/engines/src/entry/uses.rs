#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uses {
    Every,
    Check(&'static str),
    Param(&'static str),
    Config,
}
