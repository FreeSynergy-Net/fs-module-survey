//! The totals of one question as the one cell people read.
//!
//! Pattern: Value Object (read only) – the labels are the options the creator wrote, the numbers are the totals of the kind.
//! A held-back total is an empty cell: it is never replaced by a hint of what it would be.

use crate::kind::{Question, QuestionSummary};

/// The cell: `label: count` per option, or the free texts, each part after `; `.
pub(super) fn cell(q: &Question, s: &QuestionSummary) -> String {
    if s.hidden {
        return String::new();
    }
    let label = |option: &str| {
        q.options
            .iter()
            .find(|c| c.id == option)
            .map_or(option, |c| c.label.as_str())
            .to_owned()
    };
    let counts = s
        .counts
        .iter()
        .map(|c| format!("{}: {}", label(&c.option), c.count));
    counts
        .chain(s.texts.iter().cloned())
        .collect::<Vec<_>>()
        .join("; ")
}
