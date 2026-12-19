//! `fs-survey-service`: the survey module as a service (one process per person) over fs-rpc. Everything of the start (the
//! words, the socket, the heartbeat, the exit) is the shell of every module service; the module states [`SurveyModule`].
//!
//! Pattern: Facade - this file only declares the module and re-exports.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod start;

pub use start::SurveyModule;
