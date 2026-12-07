//! A question and the totals of one question.
//!
//! Pattern: Value Object – plain records.

/// One option of a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// Id, unique within the question.
    pub id: String,
    /// What people read.
    pub label: String,
}

/// The limits of one question. The field-types cut (FT-1) brings the shared `Limits`; only these two parts are used here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    /// Smallest number or score.
    pub min: Option<i64>,
    /// Largest number or score.
    pub max: Option<i64>,
}

/// A question of a survey.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// Id.
    pub id: String,
    /// The key of its kind.
    pub kind: String,
    /// The question as people read it.
    pub title: String,
    /// The options, in order.
    pub options: Vec<Choice>,
    /// Bounds.
    pub limits: Limits,
    /// Must be answered when it is asked.
    pub required: bool,
}

/// How often one option (or one value) was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionCount {
    /// Option id, or the value as text.
    pub option: String,
    /// How often.
    pub count: u32,
}

/// The totals of one question.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestionSummary {
    /// How many answered.
    pub answers: u32,
    /// The totals are held back.
    pub hidden: bool,
    /// Counts.
    pub counts: Vec<OptionCount>,
    /// Mean of numbers, scale points, or days since 1970-01-01 of dates.
    pub mean: Option<f64>,
    /// Free texts, sorted (their order says nothing about who came first).
    pub texts: Vec<String>,
}
