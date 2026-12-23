use std::path::{Component, Path};

pub(crate) fn is_plain_name(name: &str) -> bool {
    matches!(Path::new(name).components().next(), Some(Component::Normal(part)) if part == name)
}
