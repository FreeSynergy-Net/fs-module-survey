//! Which survey a scope names, and who may read it.
//!
//! Pattern: Specification – a survey the sender did not make is not found.

use fs_interfaces::module::{Context, Refusal, RightsRules};
use fs_objects::v5::codec::parse_id;
use fs_types::ObjectId;

use crate::refuse::not_found;

/// The survey a scope names: `urn:uuid:<id>`, the id a row of the list has.
pub(super) fn survey_of(scope: &str) -> Result<ObjectId, Refusal> {
    scope
        .strip_prefix("urn:uuid:")
        .and_then(parse_id)
        .ok_or_else(|| {
            Refusal::unknown_scope("the scope is the id of a survey, as the list gives it")
        })
}

/// A survey the sender did not make is not found, the same answer as for one that is not there.
pub(super) fn creator_only(
    who: &Context,
    rules: &dyn RightsRules,
    scope: &str,
) -> Result<(), Refusal> {
    match rules.hidden(who, scope, "name") {
        None => Ok(()),
        Some(_) => Err(not_found()),
    }
}
