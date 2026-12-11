//! `Engine::needs_graph`: whether the engine needs Ting's code graph.

use super::Engine;

impl Engine {
    /// True for Ting only: a rule on it is "not available" where there is no Ting.
    pub fn needs_graph(self) -> bool {
        matches!(self, Engine::Tessera)
    }
}
