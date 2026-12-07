//! `public` (a public link): registered, refuses everything until it is built.
//!
//! Pattern: Null Object.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Keyed;

use super::{Entry, FLOOR, IssuedTokens, Participation, Shown};
use crate::refuse::forbidden;

pub(super) struct Public;

impl Keyed for Public {
    fn key(&self) -> &'static str {
        "public"
    }
}

impl Participation for Public {
    fn floor(&self) -> Option<u16> {
        Some(FLOOR)
    }

    fn admit(&self, _shown: &Shown, _tokens: &dyn IssuedTokens) -> Result<Entry, Refusal> {
        Err(forbidden("way-not-built-yet"))
    }

    fn built(&self) -> bool {
        false
    }
}
