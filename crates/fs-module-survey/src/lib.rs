//! FreeSynergy module survey: ask and collect (cut `decisions-surveys`, package DS-3).
//!
//! Pattern: Strategy in a Registry (kinds of question), Factory Method in a Registry (answer conditions), Command handlers.
//! Not here: counting procedures (`fs-tally`), decisions, windows, and until DS-4 the ways in, the ballot box and submit.

#![forbid(unsafe_code)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

pub mod command;
pub mod condition;
pub mod kind;
pub mod refuse;
pub mod state;
pub mod store;
