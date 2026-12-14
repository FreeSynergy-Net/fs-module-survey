//! A stored condition: whether it is well made, and whether it asks its question.
//!
//! Pattern: Specification – the description goes through the makers (never read by hand) and is asked about the answers
//! to the questions before it.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{Answer as Said, Condition, ConditionSpec, Router};
use fs_types::Utc;

use super::design::check;
use super::makers::standard;
use crate::kind::{Question, QuestionKinds};
use crate::refuse::bad;

/// The object of `spec`, asked about `facts`. The registry is the one list of the kinds a condition may name.
fn make(spec: &ConditionSpec, facts: &[Value]) -> Result<Box<dyn Condition>, Refusal> {
    let makers = standard();
    let bound = spec.about(facts)?;
    makers
        .get(bound.kind())
        .ok_or_else(|| bad("condition-kind-unknown"))?
        .make(&bound, &makers)
}

/// Whether the makers build `spec`: every node of it, asked about nothing.
///
/// # Errors
/// `bad-arguments`.
pub(crate) fn builds(spec: &ConditionSpec) -> Result<(), Refusal> {
    make(spec, &[]).map(drop)
}

/// A condition of the question that comes after `earlier`: the makers build it and the design check passes.
///
/// # Errors
/// `bad-arguments`.
pub fn well_made(
    spec: &ConditionSpec,
    earlier: &[Question],
    kinds: &QuestionKinds,
) -> Result<(), Refusal> {
    builds(spec)?;
    check(spec, earlier, kinds)
}

/// Whether the question of `spec` is asked, given the `facts` of the questions before it. Only a clear yes asks; the
/// leaves of this module read no bus, so their answer is there at once, and one that is not counts as not decided.
///
/// # Errors
/// `bad-arguments`: the description does not build.
pub fn is_asked(spec: &ConditionSpec, facts: &[Value]) -> Result<bool, Refusal> {
    let made = make(spec, facts)?;
    let bus = Router::new();
    let said = pin!(made.fulfilled(&bus, Utc::from_millis(0)));
    Ok(said.poll(&mut Context::from_waker(Waker::noop())) == Poll::Ready(Said::Yes))
}
