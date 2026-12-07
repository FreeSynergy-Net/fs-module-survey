//! The arguments of a question: `title`, `required`, `min`, `max`, `option.<n>.id`, `option.<n>.label` (n from 1).
//!
//! Pattern: Builder – applies what was given to a question.

use fs_interfaces::module::Refusal;

use super::args::Args;
use crate::kind::{Choice, Question, QuestionKinds, standard};
use crate::refuse::bad;

/// The most options one question takes.
const OPTIONS_MAX: usize = 200;

pub(super) fn known(name: &str) -> bool {
    matches!(name, "kind" | "title" | "required" | "min" | "max") || name.starts_with("option.")
}

/// All options given, or `None` when no `option.` argument came.
fn options(args: &Args<'_>) -> Result<Option<Vec<Choice>>, Refusal> {
    let given = args
        .names()
        .filter(|(k, _)| k.starts_with("option."))
        .count();
    if given == 0 {
        return Ok(None);
    }
    let mut out = Vec::new();
    for n in 1..=OPTIONS_MAX {
        let part = |p: &str| args.get(&format!("option.{n}.{p}"));
        let (Some(id), Some(label)) = (part("id"), part("label")) else {
            break;
        };
        out.push(Choice {
            id: id.to_owned(),
            label: label.to_owned(),
        });
    }
    if out.len() * 2 != given {
        return Err(bad("options-incomplete"));
    }
    Ok(Some(out))
}

/// `q` with what the arguments say, checked by the object of its kind.
pub(super) fn apply(mut q: Question, args: &Args<'_>) -> Result<Question, Refusal> {
    if let Some(title) = args.get("title") {
        title.clone_into(&mut q.title);
    }
    if let Some(r) = args.get("required") {
        q.required = r.parse().map_err(|_| bad("required-is-true-or-false"))?;
    }
    q.limits.min = args.number("min")?.or(q.limits.min);
    q.limits.max = args.number("max")?.or(q.limits.max);
    if let Some(o) = options(args)? {
        q.options = o;
    }
    check(&standard(), &q)?;
    Ok(q)
}

pub(super) fn check(kinds: &QuestionKinds, q: &Question) -> Result<(), Refusal> {
    kinds
        .get(&q.kind)
        .ok_or_else(|| bad("question-kind-unknown"))?
        .check_design(q)
}
