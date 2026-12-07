//! Pick one.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;
use fs_tally::Ballot;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};
use crate::refuse::bad;

pub(super) struct SingleChoice;

impl Keyed for SingleChoice {
    fn key(&self) -> &'static str {
        "single-choice"
    }
}

impl QuestionKind for SingleChoice {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::choice_design(q)
    }

    fn check_answer(&self, q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        if given.0.len() > 1 {
            return Err(bad("answer-takes-one-mark"));
        }
        parts::option_marks(q, given, false)
    }

    fn summarize(&self, q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        parts::option_totals(q, answers, shown, |m| m)
    }

    fn ballot(&self, _q: &Question, a: &Answer) -> Option<Ballot> {
        parts::ids(a).into_iter().next().map(Ballot::Single)
    }

    fn cell(&self, q: &Question, a: &Answer) -> String {
        parts::labels(q, a)
    }

    fn shape(&self) -> Shape {
        Shape::OneOf
    }
}
