//! The graph engine's entry (`Engine::Tessera`, `ts slop --json`), which no rule runs.
//! This build has no adapter for it: Ting (`ccting`) defines no finding record for cctao to read yet, so the entry is
//! never available, `hits_tessera` makes every `Engine::Tessera` rule not available and `ts` is never run.

mod hits_tessera;
mod no_adapter;
mod tessera_entry;

#[cfg(test)]
mod hits_tessera_tests;
#[cfg(test)]
mod no_adapter_tests;
#[cfg(test)]
mod tessera_entry_tests;

pub(crate) use hits_tessera::hits_tessera;
pub use tessera_entry::TESSERA;
