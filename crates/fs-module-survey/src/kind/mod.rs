//! The kinds of question.
//!
//! Pattern: Strategy in a Registry – one object per kind; `standard` is the only place that lists them.

mod answer;
mod date;
mod field;
mod multiple_choice;
mod number;
mod option_scores;
mod parts;
mod question;
mod question_kind;
mod ranking;
mod scale;
mod single_choice;
mod text;

pub use answer::{Answer, Mark};
pub use field::check_text;
pub use question::{Choice, Limits, OptionCount, Question, QuestionSummary};
pub use question_kind::{QuestionKind, QuestionKinds, Shape};

mod standard;

pub use standard::standard;
