//! The ways in (SECURITY).
//!
//! Pattern: Strategy in a Registry – ONE way a survey lets people in: which proof it takes, what is kept of the person,
//! whether its box may ever be opened. Deviation: the object decides and returns data; the ONE door function writes.

mod anonymous_once;
mod anonymous_open;
mod named;
mod participation;
mod public;
mod shown;
mod standard;

pub use fs_ballot::TokenHash;
pub use participation::{Entry, FLOOR, IssuedTokens, Participation, Roll, Ways};
pub use shown::{Class, Shown, Token};
pub use standard::standard;
