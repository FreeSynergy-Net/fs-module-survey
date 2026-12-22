//! The module's database: typed tables over `fs_objects::v5`, one transaction per command.
//!
//! Pattern: Repository + Unit of Work.

mod answers;
pub mod boxed;
mod condition;
mod error;
mod ledger;
mod read;
mod tables;
mod tables_box;
mod view;
mod write;

pub(crate) use answers::{add_tokens, is_invited, keep, record_invited, spend, token_class};
pub(crate) use condition::{conditions, put_condition};
pub(crate) use error::layer;
pub use ledger::Ledger;
pub(crate) use read::{SurveyRow, question, questions, survey, survey_of_question};
pub use tables::DOMAIN;
pub(crate) use tables::{CATEGORY, SURVEY};
pub(crate) use view::{answered, lines, named_sheets, question_titles};
pub(crate) use write::{put_question, set_positions};

mod db;

pub use db::{Encryption, Store};
