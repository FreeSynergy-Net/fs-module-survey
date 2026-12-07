//! The makers of the five leaves.
//!
//! Pattern: Factory Method in a Registry – `each_leaf` is the only place that lists the leaves.

use std::collections::BTreeMap;
use std::marker::PhantomData;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{
    ABOUT, Condition, ConditionMaker, ConditionSpec, Keyed, Refused, Registry, register_combinators,
};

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

/// What the design check has to know of a leaf, said by its test.
pub(super) struct Needs {
    /// The question asked about must have a number.
    pub number: bool,
    /// `value` names an option, where the question has options.
    pub option: bool,
}

/// Pattern: Visitor – one thing done with every leaf of this module.
trait EveryLeaf {
    fn leaf<T: Test>(&mut self) -> Result<(), Refused>;
}

/// The one list of the leaves.
fn each_leaf(visit: &mut impl EveryLeaf) -> Result<(), Refused> {
    visit.leaf::<Answered>()?;
    visit.leaf::<Equals>()?;
    visit.leaf::<Includes>()?;
    visit.leaf::<AtLeast>()?;
    visit.leaf::<AtMost>()
}

struct Register<'a>(&'a mut Registry<dyn ConditionMaker>);

impl EveryLeaf for Register<'_> {
    fn leaf<T: Test>(&mut self) -> Result<(), Refused> {
        self.0.register(Box::new(Maker::<T>(PhantomData)))?;
        Ok(())
    }
}

struct Find<'a> {
    key: &'a str,
    found: Option<Needs>,
}

impl EveryLeaf for Find<'_> {
    fn leaf<T: Test>(&mut self) -> Result<(), Refused> {
        if T::KEY == self.key {
            self.found = Some(Needs {
                number: T::NUMBER,
                option: T::OPTION,
            });
        }
        Ok(())
    }
}

/// The needs of the leaf with this key; `None` = not a leaf of this module.
pub(super) fn needs(key: &str) -> Option<Needs> {
    let mut find = Find { key, found: None };
    // Looking refuses nothing.
    let _ = each_leaf(&mut find);
    find.found
}

/// Add the five leaves to a registry that may hold the combinators and leaves of others.
///
/// # Errors
/// A key is taken already.
pub fn register(makers: &mut Registry<dyn ConditionMaker>) -> Result<(), Refused> {
    each_leaf(&mut Register(makers))
}

/// The registry of a condition of this module: the five leaves and the combinators of the contract.
#[must_use]
pub fn standard() -> Registry<dyn ConditionMaker> {
    let mut makers = Registry::new();
    // The keys are constants and differ (test `five_leaves_and_four_combinators`).
    let _ = register(&mut makers).and_then(|()| register_combinators(&mut makers));
    makers
}
