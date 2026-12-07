//! The names of the marks of a sheet, as wire arguments and as facts.
//!
//! Pattern: Value Object – one place spells `answer.<question>.<n>.option|weight|text`.

use fs_interfaces::module::Value;
use fs_interfaces::object::ABOUT;

use crate::kind::Answer;

/// The arguments of one answer (n from 1): the order is in the name.
#[must_use]
pub fn wire(question: &str, answer: &Answer) -> Vec<Value> {
    let mut out = Vec::new();
    for (i, m) in answer.0.iter().enumerate() {
        let weight = m.weight.map(|w| w.to_string());
        let named = [
            ("option", m.option.as_deref()),
            ("weight", weight.as_deref()),
            ("text", m.text.as_deref()),
        ];
        for (part, text) in named {
            if let Some(text) = text {
                let path = format!("answer.{question}.{}.{part}", i + 1);
                out.push(Value::new(&path, text));
            }
        }
    }
    out
}

/// The facts of the questions that were REACHED: `about.answered.<q>` and the marks. A question that is not in `sheet`
/// has no fact, so a condition on it is `Open`.
#[must_use]
pub fn facts(sheet: &[(&str, &Answer)]) -> Vec<Value> {
    let mut out = Vec::new();
    for (question, answer) in sheet {
        let answered = if answer.0.is_empty() { "no" } else { "yes" };
        out.push(Value::new(&format!("{ABOUT}answered.{question}"), answered));
        for v in wire(question, answer) {
            out.push(Value::new(&format!("{ABOUT}{}", v.path), &v.text));
        }
    }
    out
}
