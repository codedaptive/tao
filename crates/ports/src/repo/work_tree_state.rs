#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum WorkTreeState {
    CheckedOut,
    LeftOut,
    Missing,
}
