//! `anonymous-open`: anyone let in, the person is never kept.
//!
//! Pattern: Strategy – one way in.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Class, Entry, FLOOR, IssuedTokens, Participation, Shown};
use crate::refuse::forbidden;

pub(super) struct AnonymousOpen;

impl Keyed for AnonymousOpen {
    fn key(&self) -> &'static str {
        "anonymous-open"
    }
}

impl Participation for AnonymousOpen {
    fn floor(&self) -> Option<u16> {
        Some(FLOOR)
    }

    fn admit(&self, shown: &Shown, _tokens: &dyn IssuedTokens) -> Result<Entry, Refusal> {
        let (class, unproven) = match shown {
            Shown::Sender { class, .. } => (*class, false),
            Shown::Word { ai: Some(false) } => (Class::Person, true),
            Shown::Word { ai: Some(true) } => (Class::Ai, true),
            _ => return Err(forbidden("needs-a-sender-or-an-answer-on-ai")),
        };
        Ok(Entry {
            class,
            keeps: None,
            spends: None,
            unproven,
        })
    }
}
