//! Pattern: Strategy in a Registry – everything that is true of ONE kind of question; a new kind is one object + one entry.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Keyed, Registry};
use fs_tally::Ballot;

use super::{Answer, Question, QuestionSummary};

/// Pattern: Strategy in a Registry – one kind of question (`single-choice`, `multiple-choice`, `text`, `number`, `date`,
/// `scale`, `ranking`, `option-scores`). Pure: no store, no clock, no sender.
pub trait QuestionKind: Keyed + Send + Sync {
    /// Whether the question is well made for this kind (a scale has its ends, a choice has options ...).
    ///
    /// # Errors
    /// `bad-arguments` with the code of what is missing.
    fn check_design(&self, question: &Question) -> Result<(), Refusal>;

    /// The answer in its canonical form: marks of the right parts, options that exist, none twice, texts as the field
    /// type's rule returns them. An empty answer is `Ok(Answer(vec![]))` – whether the question is required is the
    /// survey's rule, not the kind's.
    ///
    /// # Errors
    /// `bad-arguments` with a code; never the text a person typed.
    fn check_answer(&self, question: &Question, given: &Answer) -> Result<Answer, Refusal>;

    /// The totals of this question over canonical answers. `shown` = false when the caller must hide them
    /// (below the smallest group): the object then returns only the number of answers.
    fn summarize(&self, question: &Question, answers: &[Answer], shown: bool) -> QuestionSummary;

    /// The ballot this answer is for a counting procedure; `None` = this kind is not counted (text, date ...).
    fn ballot(&self, _question: &Question, _answer: &Answer) -> Option<Ballot> {
        None
    }

    /// One cell of an export: the answer as people read it.
    fn cell(&self, question: &Question, answer: &Answer) -> String;

    /// How the question is said in `ActivityStreams` 2.
    fn shape(&self) -> Shape;

    /// The field type whose `Rule` checks a text mark (`text`, `date`, `whole`); `None` = the kind takes no text.
    /// The kind never checks a typed value itself (no second set of value rules).
    fn field_type(&self) -> Option<&str> {
        None
    }

    /// Whether an answer to this question is one number (what `at-least` and `at-most` compare).
    fn number(&self, _question: &Question) -> bool {
        false
    }
}

/// The question kinds of a running module.
pub type QuestionKinds = Registry<dyn QuestionKind>;

/// Pattern: Value Object – closed: the three ways AS2 `Question` says options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `oneOf`.
    OneOf,
    /// `anyOf`.
    AnyOf,
    /// Neither: a question without options.
    Plain,
}
