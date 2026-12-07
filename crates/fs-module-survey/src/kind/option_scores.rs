//! A number for each option.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;
use fs_tally::Ballot;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};

pub(super) struct OptionScores;

impl Keyed for OptionScores {
    fn key(&self) -> &'static str {
        "option-scores"
    }
}

impl QuestionKind for OptionScores {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::choice_design(q)?;
        parts::ordered_limits(q)
    }

    fn check_answer(&self, q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        let marks = parts::option_marks(q, given, true)?;
        for w in marks.0.iter().filter_map(|m| m.weight) {
            parts::within(q, i64::from(w))?;
        }
        Ok(marks)
    }

    /// How many scored each option, not the points.
    fn summarize(&self, q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        parts::option_totals(q, answers, shown, |m| m)
    }

    fn ballot(&self, _q: &Question, a: &Answer) -> Option<Ballot> {
        let score = |m: &super::Mark| Some((m.option.clone()?, m.weight?));
        (!a.0.is_empty()).then(|| Ballot::Scores(a.0.iter().filter_map(score).collect()))
    }

    fn cell(&self, q: &Question, a: &Answer) -> String {
        let one =
            |m: &super::Mark| format!("{}={}", parts::label(q, m), m.weight.unwrap_or_default());
        a.0.iter().map(one).collect::<Vec<_>>().join(";")
    }

    fn shape(&self) -> Shape {
        Shape::Plain
    }
}
