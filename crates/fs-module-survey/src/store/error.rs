//! The errors of the layer as refusals of the contract.
//!
//! Pattern: Adapter.

use fs_interfaces::module::Refusal;
use fs_objects::v5::Error;

use crate::refuse::{bad, conflict, not_found};

#[allow(clippy::needless_pass_by_value)] // used as `map_err(layer)`
pub(crate) fn layer(e: Error) -> Refusal {
    match e {
        Error::NotFound(_) => not_found(),
        Error::Changed { .. } => conflict("changed-in-the-meantime"),
        Error::Invalid(_) => bad("value-does-not-fit"),
        _ => Refusal::from_wire("unavailable", 503, "store-unavailable", None),
    }
}
