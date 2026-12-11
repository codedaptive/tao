//! `EMBEDDED_SETS`: the baseline sets built into `cctao`.

use super::baseline_set::BaselineSet;
use super::house_1::HOUSE_1;
use super::house_2::HOUSE_2;
use super::standard_1::STANDARD_1;
use super::standard_2::STANDARD_2;

pub(crate) const EMBEDDED_SETS: &[BaselineSet] = &[HOUSE_1, HOUSE_2, STANDARD_1, STANDARD_2];
