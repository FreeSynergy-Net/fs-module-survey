//! What the module answers to a read of a form: the list of surveys, one survey, the result of one survey.
//!
//! Pattern: Adapter (Projection) – the typed tables as `RecordView`s of the forms `rows@1.0` and `single-record@1.2`. Reading
//! goes through the same rules as the commands: what the sender may not see is left out whole, and nothing counts what was
//! left out. No form of our own: the names are the ones of the catalog of forms of the contract.

mod list;
mod one;
mod results;
mod said;
mod scope;
mod serve;

pub use serve::{FORM_RECORD, FORM_ROWS, page};
