//! A whole number (field type `whole`). Totals give the mean only, never the single values.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};
use crate::refuse::bad;

pub(super) struct Number;

impl Keyed for Number {
    fn key(&self) -> &'static str {
        "number"
    }
}

impl QuestionKind for Number {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::without_options(q)?;
        parts::ordered_limits(q)
    }

    fn check_answer(&self, q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        let text = parts::one_text("whole", given)?;
        if let Some(t) = &text {
            parts::within(q, t.parse().map_err(|_| bad("answer-out-of-bounds"))?)?;
        }
        Ok(parts::text_answer(text))
    }

    fn summarize(&self, _q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        let mut s = parts::head(answers, shown);
        if shown {
            let n: Vec<f64> = answers
                .iter()
                .flat_map(parts::texts)
                .filter_map(|t| t.parse().ok())
                .collect();
            s.mean = parts::mean(&n);
        }
        s
    }

    fn cell(&self, _q: &Question, a: &Answer) -> String {
        parts::texts(a).collect()
    }

    fn shape(&self) -> Shape {
        Shape::Plain
    }

    fn field_type(&self) -> Option<&str> {
        Some("whole")
    }

    fn number(&self, _q: &Question) -> bool {
        true
    }
}
