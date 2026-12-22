use crate::host::Host;
use crate::types::{Hit, Stop};
use rules::Rule;
use std::path::Path;

pub(crate) type HitsFn<'a> = dyn Fn(&Rule, Result<&Path, &Stop>, &Host) -> Result<Vec<Hit>, Stop> + 'a;
