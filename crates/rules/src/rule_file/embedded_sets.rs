use super::baseline_set::BaselineSet;
use super::comments_1::COMMENTS_1;
use super::comments_2::COMMENTS_2;
use super::comments_3::COMMENTS_3;
use super::comments_4::COMMENTS_4;
use super::comments_5::COMMENTS_5;
use super::house_1::HOUSE_1;
use super::house_2::HOUSE_2;
use super::paths_1::PATHS_1;
use super::standard_1::STANDARD_1;
use super::standard_2::STANDARD_2;
use super::standard_3::STANDARD_3;
use super::standard_4::STANDARD_4;
use super::standard_5::STANDARD_5;
use super::standard_6::STANDARD_6;

pub(crate) const EMBEDDED_SETS: &[BaselineSet] = &[
    COMMENTS_1, COMMENTS_2, COMMENTS_3, COMMENTS_4, COMMENTS_5, HOUSE_1, HOUSE_2, PATHS_1,
    STANDARD_1, STANDARD_2, STANDARD_3, STANDARD_4, STANDARD_5, STANDARD_6,
];
