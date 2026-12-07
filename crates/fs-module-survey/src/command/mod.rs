//! The commands, one object each.
//!
//! Pattern: Command handlers in a Registry – `handlers` is the only place that lists them. Handlers check no rights (the
//! wrapper asked the rules before) and take the sender from the stamp only.

mod args;
mod invite;
mod respond;
mod sheet;
mod question;
mod question_args;
mod step;
mod survey;
mod trash;
mod unit;

mod registry;

pub use registry::handlers;
