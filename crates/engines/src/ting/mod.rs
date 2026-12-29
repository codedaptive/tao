mod hits_ting;
mod no_adapter;
mod ting_entry;

#[cfg(test)]
mod hits_ting_tests;
#[cfg(test)]
mod ting_entry_tests;

pub(crate) use hits_ting::hits_ting;
pub use ting_entry::TING;
