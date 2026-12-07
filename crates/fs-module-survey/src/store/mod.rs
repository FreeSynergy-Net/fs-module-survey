//! The module's database: typed tables over `fs_objects::v5`, one transaction per command.
//!
//! Pattern: Repository + Unit of Work.

mod answers;
pub mod boxed;
mod condition;
mod error;
mod read;
mod tables;
mod tables_box;
mod write;

pub(crate) use answers::{add_tokens, is_invited, keep, record_invited, spend, token_class};
pub(crate) use condition::{conditions, put_condition};
pub(crate) use error::layer;
pub(crate) use read::{SurveyRow, question, questions, survey, survey_of_question};
pub use tables::DOMAIN;
pub(crate) use tables::{CATEGORY, SURVEY};
pub(crate) use write::{put_question, set_positions};

mod db;

pub use db::Store;
