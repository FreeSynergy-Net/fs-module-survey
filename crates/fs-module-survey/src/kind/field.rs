//! The value rules of a text mark. FT-1 (field types) changes THIS file only.
//!
//! Pattern: Adapter – the field-type word to the rule of `fs-types`.

use fs_interfaces::module::Refusal;
use fs_types::{BasicRules, types_capnp::BasicType};

use crate::refuse::bad;

const WORDS: [(&str, BasicType); 3] = [
    ("text", BasicType::Text),
    ("date", BasicType::Date),
    ("whole", BasicType::Whole),
];

/// The canonical text of `typed` as the field type `word`.
///
/// # Errors
/// `bad-arguments`: unknown field type, or the rule refuses the text (which is never repeated).
pub fn check_text(word: &str, typed: &str) -> Result<String, Refusal> {
    let kind = WORDS
        .iter()
        .find(|(w, _)| *w == word)
        .ok_or_else(|| bad("field-type-unknown"))?
        .1;
    BasicRules::standard()
        .check(kind, typed, &[])
        .map_err(|_| bad("answer-value-not-valid"))
}
