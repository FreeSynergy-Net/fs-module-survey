//! The answer conditions: "show question 5 if question 2 was answered with X".
//!
//! Pattern: Factory Method in a Registry – five leaf makers; AND / OR / NOT come from the contract. The leaves read ONLY
//! `about.` facts, never the bus, so the same objects run in a frontend and in the module.

mod asked;
mod design;
mod facts;
mod leaf;
mod makers;

pub use asked::{is_asked, well_made};
pub use design::check as check_design;
pub use facts::{facts, wire};
pub use makers::{register, standard};
