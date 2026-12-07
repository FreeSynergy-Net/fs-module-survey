//! Checks and totals several kinds share.
//!
//! Pattern: Specification – small predicates and folds; no kind is named here.

use std::collections::{BTreeMap, BTreeSet};

use fs_interfaces::module::Refusal;

use super::{Answer, Mark, OptionCount, Question, QuestionSummary, check_text};
use crate::refuse::bad;

/// A title, unique non-empty option ids with labels.
pub(super) fn design(q: &Question) -> Result<(), Refusal> {
    if q.title.trim().is_empty() {
        return Err(bad("question-needs-a-title"));
    }
    let mut seen = BTreeSet::new();
    let fine = |c: &super::Choice| !c.id.is_empty() && !c.label.trim().is_empty();
    if !q.options.iter().all(|c| fine(c) && seen.insert(&c.id)) {
        return Err(bad("option-empty-or-twice"));
    }
    Ok(())
}

/// A title and no options.
pub(super) fn without_options(q: &Question) -> Result<(), Refusal> {
    design(q)?;
    if q.options.is_empty() {
        Ok(())
    } else {
        Err(bad("question-takes-no-options"))
    }
}

/// `min` not above `max`.
pub(super) fn ordered_limits(q: &Question) -> Result<(), Refusal> {
    match (q.limits.min, q.limits.max) {
        (Some(a), Some(b)) if a > b => Err(bad("min-above-max")),
        _ => Ok(()),
    }
}

pub(super) fn within(q: &Question, v: i64) -> Result<(), Refusal> {
    if q.limits.min.is_some_and(|m| v < m) || q.limits.max.is_some_and(|m| v > m) {
        return Err(bad("answer-out-of-bounds"));
    }
    Ok(())
}

/// Marks that name options: each exists, none twice, a weight exactly where `weighted`, no text.
pub(super) fn option_marks(
    q: &Question,
    given: &Answer,
    weighted: bool,
) -> Result<Answer, Refusal> {
    let mut seen = BTreeSet::new();
    for m in &given.0 {
        let Some(id) = &m.option else {
            return Err(bad("answer-mark-needs-an-option"));
        };
        if m.text.is_some() || m.weight.is_some() != weighted {
            return Err(bad("answer-mark-part-not-taken"));
        }
        if !q.options.iter().any(|c| &c.id == id) || !seen.insert(id) {
            return Err(bad("option-unknown-or-twice"));
        }
    }
    Ok(given.clone())
}

/// At most one mark of a text, checked by the field type; blank text is no answer.
pub(super) fn one_text(word: &str, given: &Answer) -> Result<Option<String>, Refusal> {
    let [m] = given.0.as_slice() else {
        return match given.0.len() {
            0 => Ok(None),
            _ => Err(bad("answer-takes-one-mark")),
        };
    };
    match (&m.option, m.weight, &m.text) {
        (None, None, Some(t)) if t.trim().is_empty() => Ok(None),
        (None, None, Some(t)) => check_text(word, t).map(Some),
        _ => Err(bad("answer-mark-part-not-taken")),
    }
}

pub(super) fn text_answer(text: Option<String>) -> Answer {
    Answer(
        text.map(|t| Mark::new(None, None, Some(&t)))
            .into_iter()
            .collect(),
    )
}

/// The number of answers that say something; `hidden` when not shown.
pub(super) fn head(answers: &[Answer], shown: bool) -> QuestionSummary {
    let n = answers.iter().filter(|a| !a.0.is_empty()).count();
    QuestionSummary {
        answers: u32::try_from(n).unwrap_or(u32::MAX),
        hidden: !shown,
        ..QuestionSummary::default()
    }
}

/// Counts per option of the question, over the marks `picked` takes of each answer.
pub(super) fn option_totals(
    q: &Question,
    answers: &[Answer],
    shown: bool,
    picked: fn(&[Mark]) -> &[Mark],
) -> QuestionSummary {
    let mut s = head(answers, shown);
    if !shown {
        return s;
    }
    let mut by: BTreeMap<&str, u32> = BTreeMap::new();
    for m in answers.iter().flat_map(|a| picked(&a.0)) {
        if let Some(id) = &m.option {
            *by.entry(id).or_default() += 1;
        }
    }
    s.counts = q
        .options
        .iter()
        .map(|c| OptionCount {
            option: c.id.clone(),
            count: by.get(c.id.as_str()).copied().unwrap_or(0),
        })
        .collect();
    s
}

pub(super) fn mean(nums: &[f64]) -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    (!nums.is_empty()).then(|| nums.iter().sum::<f64>() / nums.len() as f64)
}

/// The label of an option; the id when it is gone.
pub(super) fn label<'a>(q: &'a Question, mark: &'a Mark) -> &'a str {
    let id = mark.option.as_deref().unwrap_or_default();
    q.options
        .iter()
        .find(|c| c.id == id)
        .map_or(id, |c| c.label.as_str())
}

pub(super) fn labels(q: &Question, a: &Answer) -> String {
    a.0.iter()
        .map(|m| label(q, m))
        .collect::<Vec<_>>()
        .join(";")
}

pub(super) fn texts(a: &Answer) -> impl Iterator<Item = &str> {
    a.0.iter().filter_map(|m| m.text.as_deref())
}

pub(super) fn ids(a: &Answer) -> Vec<String> {
    a.0.iter().filter_map(|m| m.option.clone()).collect()
}

/// A choice has at least two options.
pub(super) fn choice_design(q: &Question) -> Result<(), Refusal> {
    design(q)?;
    if q.options.len() < 2 {
        return Err(bad("choice-needs-two-options"));
    }
    Ok(())
}
