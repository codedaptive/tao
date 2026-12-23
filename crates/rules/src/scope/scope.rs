use globset::GlobSet;

#[derive(Debug, Clone)]
pub struct Scope {
    pub(super) include: Option<GlobSet>,
    pub(super) exclude: GlobSet,
    pub(super) excludes_all: bool,
    pub(super) kits: Option<GlobSet>,
}
