//! A calendar day (field type `date`). Totals give the mean day only, never the single values.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;
use fs_types::{BasicValue, Date};

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};

pub(super) struct DateKind;

impl Keyed for DateKind {
    fn key(&self) -> &'static str {
        "date"
    }
}

/// Days since 1970-01-01.
fn day(text: &str) -> Option<f64> {
    let epoch = Date::parse("1970-01-01").ok()?;
    let days = epoch.days_until(&Date::parse(text).ok()?);
    i32::try_from(days).ok().map(f64::from)
}

impl QuestionKind for DateKind {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::without_options(q)
    }

    fn check_answer(&self, _q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        parts::one_text("date", given).map(parts::text_answer)
    }

    fn summarize(&self, _q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        let mut s = parts::head(answers, shown);
        if shown {
            let d: Vec<f64> = answers
                .iter()
                .flat_map(parts::texts)
                .filter_map(day)
                .collect();
            s.mean = parts::mean(&d);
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
        Some("date")
    }
}
