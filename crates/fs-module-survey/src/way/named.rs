//! `named`: the answers stay with the person.
//!
//! Pattern: Strategy – one way in.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Entry, IssuedTokens, Participation, Shown};
use crate::refuse::forbidden;

pub(super) struct Named;

impl Keyed for Named {
    fn key(&self) -> &'static str {
        "named"
    }
}

impl Participation for Named {
    fn floor(&self) -> Option<u16> {
        None
    }

    fn admit(&self, shown: &Shown, _tokens: &dyn IssuedTokens) -> Result<Entry, Refusal> {
        let Shown::Sender { person, class } = shown else {
            return Err(forbidden("needs-a-sender"));
        };
        Ok(Entry {
            class: *class,
            keeps: Some(person.clone()),
            spends: None,
            unproven: false,
        })
    }
}
