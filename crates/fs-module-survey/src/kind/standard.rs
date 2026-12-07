//! The list of the kinds.
//!
//! Pattern: Registry – the only place that names them.

use super::{
    QuestionKind, QuestionKinds, date, multiple_choice, number, option_scores, ranking, scale,
    single_choice, text,
};

/// The registry with the eight kinds of this module.
#[must_use]
pub fn standard() -> QuestionKinds {
    let mut kinds = QuestionKinds::new();
    let entries: [Box<dyn QuestionKind>; 8] = [
        Box::new(single_choice::SingleChoice),
        Box::new(multiple_choice::MultipleChoice),
        Box::new(text::Text),
        Box::new(number::Number),
        Box::new(date::DateKind),
        Box::new(scale::Scale),
        Box::new(ranking::Ranking),
        Box::new(option_scores::OptionScores),
    ];
    for entry in entries {
        // The keys are constants and differ (test `eight_kinds`).
        let _ = kinds.register(entry);
    }
    kinds
}
