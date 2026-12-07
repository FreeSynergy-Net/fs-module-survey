//! The makers of the five leaves.
//!
//! Pattern: Factory Method in a Registry – `standard` is the only place that lists the leaves.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{ABOUT, Condition, ConditionMaker, ConditionSpec, Keyed, Registry};

use super::leaf::{Answered, AtLeast, AtMost, Equals, Includes, Leaf, Test};
use crate::refuse::bad;

struct Maker<T: Test>(PhantomData<T>);

impl<T: Test> Keyed for Maker<T> {
    fn key(&self) -> &'static str {
        T::KEY
    }
}

impl<T: Test> ConditionMaker for Maker<T> {
    fn make(
        &self,
        spec: &ConditionSpec,
        _makers: &Registry<dyn ConditionMaker>,
    ) -> Result<Box<dyn Condition>, Refusal> {
        if !spec.parts.is_empty() {
            return Err(bad("condition-leaf-has-no-parts"));
        }
        let (mut question, mut value) = (None, None);
        let mut about = BTreeMap::new();
        for a in &spec.args {
            let twice = match a.path.as_str() {
                "question" => question.replace(a.text.clone()).is_some(),
                "value" if T::VALUE => value.replace(a.text.clone()).is_some(),
                p if p.starts_with(ABOUT) => about.insert(a.path.clone(), a.text.clone()).is_some(),
                _ => return Err(bad("condition-argument-unknown")),
            };
            if twice {
                return Err(bad("condition-argument-twice"));
            }
        }
        let question = question
            .filter(|q| !q.is_empty())
            .ok_or_else(|| bad("condition-needs-a-question"))?;
        if T::VALUE && value.is_none() {
            return Err(bad("condition-needs-a-value"));
        }
        let value = value.unwrap_or_default();
        if T::NUMBER && value.parse::<i64>().is_err() {
            return Err(bad("condition-value-not-a-number"));
        }
        Ok(Box::new(Leaf::<T> {
            test: PhantomData,
            question,
            value,
            about,
        }))
    }
}

/// Add the five leaves to a registry that may hold the combinators and leaves of others.
///
/// # Errors
/// A key is taken already.
pub fn register(
    makers: &mut Registry<dyn ConditionMaker>,
) -> Result<(), fs_interfaces::object::Refused> {
    makers
        .register(Box::new(Maker::<Answered>(PhantomData)))?
        .register(Box::new(Maker::<Equals>(PhantomData)))?
        .register(Box::new(Maker::<Includes>(PhantomData)))?
        .register(Box::new(Maker::<AtLeast>(PhantomData)))?
        .register(Box::new(Maker::<AtMost>(PhantomData)))?;
    Ok(())
}

/// A registry with the five leaves only.
#[must_use]
pub fn standard() -> Registry<dyn ConditionMaker> {
    let mut makers = Registry::new();
    // The five keys are constants and differ (test `five_makers`).
    let _ = register(&mut makers);
    makers
}
