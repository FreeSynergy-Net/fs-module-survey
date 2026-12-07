//! What a person put down for ONE question.
//! Pattern: Value Object – closed: an option, a number, a text; which of them a question takes is its kind's rule.

/// One mark. A kind refuses a mark that fills a part it does not take.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Mark {
    /// The id of an option of the question.
    pub option: Option<String>,
    /// A whole number: a point on a scale, a score for `option`.
    pub weight: Option<i32>,
    /// The canonical text of a field type (text, date, number) – as its `Rule` returned it.
    pub text: Option<String>,
}

impl Mark {
    /// A mark of any parts.
    #[must_use]
    pub fn new(option: Option<&str>, weight: Option<i32>, text: Option<&str>) -> Self {
        Self {
            option: option.map(str::to_owned),
            weight,
            text: text.map(str::to_owned),
        }
    }
}

/// The marks of one answer, in the order given (the order IS the ranking).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer(pub Vec<Mark>);
