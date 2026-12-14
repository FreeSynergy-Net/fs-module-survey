//! The five leaves: one object per comparison over the marks of ONE question.
//!
//! Pattern: Strategy (the test) in a Specification (the leaf of the contract's condition).

use std::collections::BTreeMap;

use fs_interfaces::object::{ABOUT, Answer as Said, Answering, Condition, Dispatch};
use fs_types::Utc;

/// One mark as the facts say it.
#[derive(Default)]
pub(super) struct Seen {
    pub option: Option<String>,
    pub weight: Option<String>,
    pub text: Option<String>,
}

/// Pattern: Strategy – whether the marks of an answered question fulfil the comparison with `value`.
pub(super) trait Test: Copy + Send + Sync + 'static {
    /// The key of the leaf.
    const KEY: &'static str;
    /// Whether the leaf takes the argument `value`.
    const VALUE: bool = true;
    /// Whether `value` must be a whole number.
    const NUMBER: bool = false;
    /// Whether `value` names an option, where the question has options.
    const OPTION: bool = Self::VALUE && !Self::NUMBER;
    fn holds(marks: &[Seen], value: &str) -> bool;
}

#[derive(Clone, Copy)]
pub(super) struct Answered;
#[derive(Clone, Copy)]
pub(super) struct Equals;
#[derive(Clone, Copy)]
pub(super) struct Includes;
#[derive(Clone, Copy)]
pub(super) struct AtLeast;
#[derive(Clone, Copy)]
pub(super) struct AtMost;

impl Test for Answered {
    const KEY: &'static str = "answer.answered";
    const VALUE: bool = false;
    fn holds(marks: &[Seen], _: &str) -> bool {
        !marks.is_empty()
    }
}

impl Test for Equals {
    const KEY: &'static str = "answer.equals";
    fn holds(marks: &[Seen], value: &str) -> bool {
        let [m] = marks else { return false };
        let weight = m.weight.as_deref().and_then(|w| w.parse::<i64>().ok());
        m.option.as_deref() == Some(value)
            || m.text.as_deref() == Some(value)
            || weight.is_some_and(|w| value.parse() == Ok(w))
    }
}

impl Test for Includes {
    const KEY: &'static str = "answer.includes";
    fn holds(marks: &[Seen], value: &str) -> bool {
        marks.iter().any(|m| m.option.as_deref() == Some(value))
    }
}

/// The number of the single mark: its weight, else its text.
fn numbers(marks: &[Seen], value: &str) -> Option<(i64, i64)> {
    let [m] = marks else { return None };
    let n = m.weight.as_deref().or(m.text.as_deref())?;
    Some((n.parse().ok()?, value.parse().ok()?))
}

impl Test for AtLeast {
    const KEY: &'static str = "answer.at-least";
    const NUMBER: bool = true;
    fn holds(marks: &[Seen], value: &str) -> bool {
        numbers(marks, value).is_some_and(|(n, v)| n >= v)
    }
}

impl Test for AtMost {
    const KEY: &'static str = "answer.at-most";
    const NUMBER: bool = true;
    fn holds(marks: &[Seen], value: &str) -> bool {
        numbers(marks, value).is_some_and(|(n, v)| n <= v)
    }
}

pub(super) struct Leaf<T: Test> {
    pub test: std::marker::PhantomData<T>,
    pub question: String,
    pub value: String,
    pub about: BTreeMap<String, String>,
}

impl<T: Test> Leaf<T> {
    fn said(&self) -> Said {
        let q = &self.question;
        match self
            .about
            .get(&format!("{ABOUT}answered.{q}"))
            .map(String::as_str)
        {
            Some("yes" | "no") => {}
            _ => return Said::Open,
        }
        let fact = |n: usize, part: &str| self.about.get(&format!("{ABOUT}answer.{q}.{n}.{part}"));
        let mut marks = Vec::new();
        for n in 1.. {
            let seen = Seen {
                option: fact(n, "option").cloned(),
                weight: fact(n, "weight").cloned(),
                text: fact(n, "text").cloned(),
            };
            if seen.option.is_none() && seen.weight.is_none() && seen.text.is_none() {
                break;
            }
            marks.push(seen);
        }
        if T::holds(&marks, &self.value) {
            Said::Yes
        } else {
            Said::No
        }
    }
}

impl<T: Test> Condition for Leaf<T> {
    fn fulfilled<'a>(&'a self, _bus: &'a dyn Dispatch, _at: Utc) -> Answering<'a> {
        let said = self.said();
        Box::pin(std::future::ready(said))
    }
}
