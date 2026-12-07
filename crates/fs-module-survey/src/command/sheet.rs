//! The arguments of an answer sheet, checked by the kinds.
//!
//! Pattern: Adapter – `answer.<question>.<n>.option|weight|text` to a sheet in the order of the questions.

use std::collections::BTreeMap;

use fs_interfaces::module::Refusal;

use super::args::Args;
use crate::kind::{Answer, Mark, Question, standard};
use crate::refuse::bad;
use crate::store::boxed::Sheet;

type Marks = BTreeMap<u32, Mark>;

fn read(args: &Args<'_>) -> Result<BTreeMap<String, Marks>, Refusal> {
    let mut out: BTreeMap<String, Marks> = BTreeMap::new();
    for (name, value) in args.names() {
        let Some(rest) = name.strip_prefix("answer.") else {
            continue;
        };
        let parts: Vec<&str> = rest.split('.').collect();
        let [question, n, part] = parts.as_slice() else {
            return Err(bad("argument-unknown"));
        };
        let n: u32 = n.parse().map_err(|_| bad("argument-unknown"))?;
        let mark = out
            .entry((*question).to_owned())
            .or_default()
            .entry(n)
            .or_default();
        match *part {
            "option" => mark.option = Some(value.to_owned()),
            "text" => mark.text = Some(value.to_owned()),
            "weight" => {
                mark.weight = Some(value.parse().map_err(|_| bad("argument-not-a-number"))?);
            }
            _ => return Err(bad("argument-unknown")),
        }
    }
    Ok(out)
}

/// The canonical sheet. With `complete` (a submit) every required question must be answered.
pub(super) fn sheet(
    args: &Args<'_>,
    questions: &[Question],
    complete: bool,
) -> Result<Sheet, Refusal> {
    let mut given = read(args)?;
    let kinds = standard();
    let mut out = Sheet::new();
    for q in questions {
        let marks = given.remove(&q.id).unwrap_or_default();
        if !marks.keys().copied().eq((1..).take(marks.len())) {
            return Err(bad("answer-marks-have-a-gap"));
        }
        let kind = kinds
            .get(&q.kind)
            .ok_or_else(|| bad("question-kind-unknown"))?;
        let answer = kind.check_answer(q, &Answer(marks.into_values().collect()))?;
        if !answer.0.is_empty() {
            out.push((q.id.clone(), answer));
        } else if complete && q.required {
            return Err(bad("required-question-not-answered"));
        }
    }
    if given.is_empty() {
        Ok(out)
    } else {
        Err(bad("question-unknown"))
    }
}
