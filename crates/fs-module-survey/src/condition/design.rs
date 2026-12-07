//! A condition of a question names only EARLIER questions, and numbers only where the kind has one.
//!
//! Pattern: Specification over the description tree.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::ConditionSpec;

use crate::kind::{Answer, Mark, Question, QuestionKind, QuestionKinds};
use crate::refuse::bad;

/// Whether the kind of `q` has a number: a `whole` text, or a lone weight – asked of the kind object itself.
fn has_number(kind: &dyn QuestionKind, q: &Question) -> bool {
    let weight = q
        .limits
        .min
        .and_then(|m| i32::try_from(m).ok())
        .unwrap_or(0);
    let lone = Answer(vec![Mark::new(None, Some(weight), None)]);
    kind.field_type() == Some("whole") || kind.check_answer(q, &lone).is_ok()
}

/// Check the leaves of `spec` against the questions BEFORE the one it belongs to (so there are no cycles).
/// Leaves that are not `answer.*` are not looked at here: the makers refuse unknown kinds.
///
/// # Errors
/// `bad-arguments`.
pub fn check(
    spec: &ConditionSpec,
    earlier: &[Question],
    kinds: &QuestionKinds,
) -> Result<(), Refusal> {
    for part in &spec.parts {
        check(part, earlier, kinds)?;
    }
    if !spec.parts.is_empty() || !spec.kind.starts_with("answer.") {
        return Ok(());
    }
    let arg = |name: &str| spec.args.iter().find(|a| a.path == name).map(|a| &a.text);
    let target = arg("question")
        .and_then(|id| earlier.iter().find(|q| &q.id == id))
        .ok_or_else(|| bad("condition-needs-an-earlier-question"))?;
    let kind = kinds
        .get(&target.kind)
        .ok_or_else(|| bad("question-kind-unknown"))?;
    if matches!(spec.kind.as_str(), "answer.at-least" | "answer.at-most")
        && !has_number(kind, target)
    {
        return Err(bad("condition-question-has-no-number"));
    }
    let named = matches!(spec.kind.as_str(), "answer.equals" | "answer.includes");
    if named
        && !target.options.is_empty()
        && !target.options.iter().any(|c| Some(&c.id) == arg("value"))
    {
        return Err(bad("condition-value-is-no-option"));
    }
    Ok(())
}
