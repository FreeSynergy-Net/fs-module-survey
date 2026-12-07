//! A calendar day (field type `date`). Totals give the number of answers only (no mean of days), never the single values.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};

pub(super) struct DateKind;

impl Keyed for DateKind {
    fn key(&self) -> &'static str {
        "date"
    }
}

impl QuestionKind for DateKind {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::without_options(q)
    }

    fn check_answer(&self, _q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        parts::one_text("date", given).map(parts::text_answer)
    }

    fn summarize(&self, _q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        parts::head(answers, shown)
    }

    fn cell(&self, _q: &Question, a: &Answer) -> String {
        parts::texts(a).collect()
    }

    fn shape(&self) -> Shape {
        Shape::Plain
    }

    fn field_type(&self) -> Option<&str> {
        Some("date")
    }
}
