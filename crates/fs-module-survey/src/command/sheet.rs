//! The arguments of an answer sheet, checked by the kinds.
//!
//! Pattern: Adapter – `answer.<question>.<n>.option|weight|text` to a sheet in the order of the questions.

use std::collections::BTreeMap;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::ConditionSpec;

use super::args::Args;
use crate::condition::{facts, is_asked};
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

/// Whether the question with condition `when` is asked after the answers in `before`.
fn asked(when: Option<&ConditionSpec>, before: &[(&str, Answer)]) -> Result<bool, Refusal> {
    let Some(spec) = when else { return Ok(true) };
    let before: Vec<(&str, &Answer)> = before.iter().map(|(q, a)| (*q, a)).collect();
    is_asked(spec, &facts(&before))
}

/// The canonical sheet. A question that is not asked must be unanswered and is not required. With `complete` (a submit)
/// every required question that is asked must be answered.
pub(super) fn sheet(
    args: &Args<'_>,
    questions: &[Question],
    when: &BTreeMap<String, ConditionSpec>,
    complete: bool,
) -> Result<Sheet, Refusal> {
    let mut given = read(args)?;
    let kinds = standard();
    let mut out = Sheet::new();
    // The earlier questions that were asked, answered or not: what a condition is asked about. A skipped one is not here.
    let mut before = Vec::with_capacity(questions.len());
    for q in questions {
        let marks = given.remove(&q.id).unwrap_or_default();
        if !marks.keys().copied().eq((1..).take(marks.len())) {
            return Err(bad("answer-marks-have-a-gap"));
        }
        let kind = kinds
            .get(&q.kind)
            .ok_or_else(|| bad("question-kind-unknown"))?;
        let answer = kind.check_answer(q, &Answer(marks.into_values().collect()))?;
        let asked = asked(when.get(&q.id), &before)?;
        if asked {
            before.push((q.id.as_str(), answer.clone()));
        }
        if !answer.0.is_empty() {
            if !asked {
                return Err(bad("question-not-asked"));
            }
            out.push((q.id.clone(), answer));
        } else if complete && asked && q.required {
            return Err(bad("required-question-not-answered"));
        }
    }
    if given.is_empty() {
        Ok(out)
    } else {
        Err(bad("question-unknown"))
    }
}
