//! What the module needs from outside: who is a person, and how a token reaches one.
//!
//! Pattern: Strategy (ports) with Null Objects that fail closed.

use std::sync::Arc;

use fs_types::ObjectId;

use crate::way::Class;

/// Pattern: Strategy – what the person module says about a person.
pub trait Marking: Send + Sync {
    /// Whether `person` is an AI; `None` = no answer.
    fn is_ai(&self, person: &str) -> Option<bool>;
}

/// The token did not reach the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotDelivered;

/// Pattern: Strategy – brings a token to the invited person and to NOBODY else; the inviter never gets it back.
pub trait Delivery: Send + Sync {
    /// # Errors
    /// It did not reach the person; nothing of the invitation is kept then.
    fn deliver(&self, person: &str, survey: ObjectId, token: &str) -> Result<(), NotDelivered>;
}

/// Pattern: Null Object – no marking: everybody counts as an AI; no delivery: no token is issued.
struct Nobody;

impl Marking for Nobody {
    fn is_ai(&self, _person: &str) -> Option<bool> {
        None
    }
}

impl Delivery for Nobody {
    fn deliver(&self, _person: &str, _survey: ObjectId, _token: &str) -> Result<(), NotDelivered> {
        Err(NotDelivered)
    }
}

/// The ports of a running module.
#[derive(Clone)]
pub struct Ports {
    /// Person or AI.
    pub marking: Arc<dyn Marking>,
    /// Tokens to people.
    pub delivery: Arc<dyn Delivery>,
}

impl Default for Ports {
    fn default() -> Self {
        Self {
            marking: Arc::new(Nobody),
            delivery: Arc::new(Nobody),
        }
    }
}

impl Ports {
    /// Only `Some(false)` is a person: doubt counts as AI.
    #[must_use]
    pub fn class_of(&self, person: &str) -> Class {
        if self.marking.is_ai(person) == Some(false) {
            Class::Person
        } else {
            Class::Ai
        }
    }
}
