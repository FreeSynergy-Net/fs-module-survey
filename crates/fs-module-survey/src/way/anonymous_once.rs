//! `anonymous-once`: one token, one sheet, nobody known.
//!
//! Pattern: Strategy – one way in.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Entry, FLOOR, IssuedTokens, Participation, Roll, Shown};
use crate::refuse::forbidden;

pub(super) struct AnonymousOnce;

impl Keyed for AnonymousOnce {
    fn key(&self) -> &'static str {
        "anonymous-once"
    }
}

impl Participation for AnonymousOnce {
    fn floor(&self) -> Option<u16> {
        Some(FLOOR)
    }

    fn admit(&self, shown: &Shown, tokens: &dyn IssuedTokens) -> Result<Entry, Refusal> {
        let Shown::Token(token) = shown else {
            return Err(forbidden("needs-a-token"));
        };
        let hash = token.hash();
        let class = tokens
            .class_of(&hash)
            .ok_or_else(|| forbidden("token-unknown-or-spent"))?;
        Ok(Entry {
            class,
            keeps: None,
            spends: Some(hash),
            unproven: false,
        })
    }

    fn roll(&self) -> Roll {
        Roll::AtInvitation
    }

    fn issues_tokens(&self) -> bool {
        true
    }
}
