//! `kit_loosenings`: the kits whose paths a change rewrote.

use super::{Loosening, LooseningKind};
use crate::RuleFile;

/// For each base kit, in base order, that now also defines by name: KitChanged when one side's `paths` holds a
/// pattern the other's lacks, patterns compared as written (order alone is no change). `about` is the kit's name;
/// `before` and `after` hold the base's and now's patterns joined with ", ". A kit only now has, or one now deletes,
/// gives nothing: a rule naming a deleted kit is already a Problem.
pub(super) fn kit_loosenings(base: &RuleFile, now: &RuleFile) -> Vec<Loosening> {
    base.kits
        .iter()
        .filter_map(|earlier| {
            let later = now.kits.iter().find(|later| later.name == earlier.name)?;
            let same = earlier.paths.iter().all(|path| later.paths.contains(path))
                && later.paths.iter().all(|path| earlier.paths.contains(path));
            (!same).then(|| Loosening {
                kind: LooseningKind::KitChanged,
                about: earlier.name.clone(),
                before: Some(earlier.paths.join(", ")),
                after: Some(later.paths.join(", ")),
            })
        })
        .collect()
}
