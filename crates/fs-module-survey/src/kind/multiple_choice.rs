//! Pick several.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;
use fs_tally::Ballot;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};

pub(super) struct MultipleChoice;

impl Keyed for MultipleChoice {
    fn key(&self) -> &'static str {
        "multiple-choice"
    }
}

impl QuestionKind for MultipleChoice {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::choice_design(q)
    }

    fn check_answer(&self, q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        parts::option_marks(q, given, false)
    }

    fn summarize(&self, q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        parts::option_totals(q, answers, shown, |m| m)
    }

    fn ballot(&self, _q: &Question, a: &Answer) -> Option<Ballot> {
        (!a.0.is_empty()).then(|| Ballot::Multiple(parts::ids(a)))
    }

    fn cell(&self, q: &Question, a: &Answer) -> String {
        parts::labels(q, a)
    }

    fn shape(&self) -> Shape {
        Shape::AnyOf
    }
}
