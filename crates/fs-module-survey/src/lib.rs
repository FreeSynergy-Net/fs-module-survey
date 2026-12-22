//! FreeSynergy module survey: ask and collect (cut `decisions-surveys`, packages DS-3, DS-4).
//!
//! Pattern: Strategy in a Registry (kinds of question), Factory Method in a Registry (answer conditions), Strategy
//! in a Registry (ways in), Command handlers.
//! Not here: counting procedures (`fs-tally`), the rules of the ballot box (`fs-ballot`), decisions, windows.

#![forbid(unsafe_code)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

pub mod command;
pub mod condition;
pub mod core;
pub mod kind;
#[cfg(feature = "maker")]
pub mod maker;
pub mod pages;
pub mod ports;
pub mod refuse;
pub mod rules;
pub mod sensitive;
pub mod state;
pub mod store;
pub mod way;

#[cfg(feature = "maker")]
pub use maker::{SurveyMaker, build, maker};
