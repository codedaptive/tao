//! `Oid`: a git object id, and its methods and trait impls.

mod oid;
mod oid_as_str;
mod oid_display;
mod oid_parse;

#[cfg(test)]
mod oid_as_str_tests;
#[cfg(test)]
mod oid_display_tests;
#[cfg(test)]
mod oid_parse_tests;
#[cfg(test)]
mod oid_tests;

pub use oid::Oid;
