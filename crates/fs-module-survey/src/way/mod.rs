//! The ways in (SECURITY).
//!
//! Pattern: Strategy in a Registry – ONE way a survey lets people in: which proof it takes, what is kept of the person,
//! whether its box may ever be opened. Deviation: the object decides and returns data; the ONE door function writes.

mod anonymous_once;
mod anonymous_open;
mod named;
mod public;
mod shown;
mod standard;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Keyed, Registry};

pub use shown::{Class, Shown, Token};
pub use standard::standard;

pub use fs_ballot::TokenHash;

/// When the electorate is asked (strategy S1). Closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Roll {
    /// The way knows the sender: `admits` is asked at every submit.
    AtEachVote,
    /// The way knows nobody at submit: `admits` is asked when the token is issued, and only then.
    AtInvitation,
}

/// What the door does with one answer sheet. Data only.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Entry {
    /// Counted as a person or as an AI (own lane, own totals).
    pub class: Class,
    /// The person the answers stay tied to; `None` = the sheet goes into the box and NOTHING about the sender is written.
    pub keeps: Option<String>,
    /// The token that is spent in the same write unit as the sheet.
    pub spends: Option<TokenHash>,
    /// The sheet came without any proof.
    pub unproven: bool,
}

/// The one question a way in may ask the box.
pub trait IssuedTokens {
    /// The class the token was issued for; `None` = unknown or spent.
    fn class_of(&self, token: &TokenHash) -> Option<Class>;
}

/// Pattern: Strategy in a Registry – one way in (`named`, `anonymous-open`, `anonymous-once`; `public` is registered
/// and refuses everything until it is built).
pub trait Participation: Keyed + Send + Sync {
    /// The smallest group this way can keep its promise with; `None` = it promises no anonymity.
    fn floor(&self) -> Option<u16>;

    /// Admit or refuse what was shown.
    ///
    /// # Errors
    /// `forbidden` with the code of the proof this way needs; no code says whether a person already answered.
    fn admit(&self, shown: &Shown, tokens: &dyn IssuedTokens) -> Result<Entry, Refusal>;

    /// When the electorate is asked.
    fn roll(&self) -> Roll {
        Roll::AtEachVote
    }

    /// Whether this way issues tokens at an invitation.
    fn issues_tokens(&self) -> bool {
        false
    }

    /// Whether a survey of this way may be published at all.
    fn built(&self) -> bool {
        true
    }
}

/// The ways in of a running module.
pub type Ways = Registry<dyn Participation>;

/// The smallest group of an anonymous way.
pub const FLOOR: u16 = 3;
