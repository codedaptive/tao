//! `LayersSpec`: a layers rule's params, as `read_layers` checked and read them.

/// The layer folders of a layers rule, relative to the rule file's folder, each with its trailing `/` dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LayersSpec {
    /// The `layers` items, lowest first; a folder's layer is its index here.
    pub(crate) layers: Vec<String>,
    /// Each `place` key, with the index in `layers` of its value: the key's folder and everything under it sit there.
    pub(crate) place: Vec<(String, usize)>,
}
