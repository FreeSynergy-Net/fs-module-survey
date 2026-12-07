//! A point on a scale with two ends.
//!
//! Pattern: Strategy – one kind of question.

use std::collections::BTreeMap;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Answer, OptionCount, Question, QuestionKind, QuestionSummary, Shape, parts};
use crate::refuse::bad;

pub(super) struct Scale;

impl Keyed for Scale {
    fn key(&self) -> &'static str {
        "scale"
    }
}

fn points(answers: &[Answer]) -> impl Iterator<Item = i32> {
    answers.iter().flat_map(|a| &a.0).filter_map(|m| m.weight)
}

impl QuestionKind for Scale {
    fn check_design(&self, q: &Question) -> Result<(), Refusal> {
        parts::without_options(q)?;
        if q.limits.min.is_none() || q.limits.max.is_none() {
            return Err(bad("scale-needs-both-ends"));
        }
        parts::ordered_limits(q)
    }

    fn check_answer(&self, q: &Question, given: &Answer) -> Result<Answer, Refusal> {
        if given.0.len() > 1 {
            return Err(bad("answer-takes-one-mark"));
        }
        for m in &given.0 {
            let (None, None, Some(w)) = (&m.option, &m.text, m.weight) else {
                return Err(bad("answer-mark-part-not-taken"));
            };
            parts::within(q, i64::from(w))?;
        }
        Ok(given.clone())
    }

    fn summarize(&self, _q: &Question, answers: &[Answer], shown: bool) -> QuestionSummary {
        let mut s = parts::head(answers, shown);
        if !shown {
            return s;
        }
        s.mean = parts::mean(&points(answers).map(f64::from).collect::<Vec<_>>());
        let mut by: BTreeMap<i32, u32> = BTreeMap::new();
        for p in points(answers) {
            *by.entry(p).or_default() += 1;
        }
        s.counts = by
            .into_iter()
            .map(|(p, count)| OptionCount {
                option: p.to_string(),
                count,
            })
            .collect();
        s
    }

    fn cell(&self, _q: &Question, a: &Answer) -> String {
        points(std::slice::from_ref(a))
            .map(|p| p.to_string())
            .collect()
    }

    fn shape(&self) -> Shape {
        Shape::Plain
    }

    fn number(&self, _q: &Question) -> bool {
        true
    }
}
