//! Free text.
//!
//! Pattern: Strategy – one kind of question.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Answer, Question, QuestionKind, QuestionSummary, Shape, parts};

pub(super) struct Text;

impl Keyed for Text {
    fn key(&self) -> &'static str {
        "text"
    }
}

impl QuestionKind for Text {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::without_options(q)
    }

    fn check_answer(&self, _q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        parts::one_text("text", given).map(parts::text_answer)
    }

    fn summarize(&self, _q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        let mut s = parts::head(answers, shown);
        if shown {
            s.texts = answers
                .iter()
                .flat_map(parts::texts)
                .map(str::to_owned)
                .collect();
            s.texts.sort_unstable();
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
        Some("text")
    }
}
