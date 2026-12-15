//! The refusals of this module: a kind, a status and a code, never the text a person typed.
//!
//! Pattern: Factory Method – one place says how each refusal looks.

use fs_interfaces::module::Refusal;

/// `bad-arguments` 400.
#[must_use]
pub fn bad(code: &str) -> Refusal {
    Refusal::from_wire("bad-arguments", 400, code, None)
}

/// `conflict` 409.
#[must_use]
pub fn conflict(code: &str) -> Refusal {
    Refusal::from_wire("conflict", 409, code, None)
}

/// `not-found` 404.
#[must_use]
pub fn not_found() -> Refusal {
    Refusal::from_wire("not-found", 404, "survey-or-question-unknown", None)
}

/// `forbidden` 403.
#[must_use]
pub fn forbidden(code: &str) -> Refusal {
    Refusal::from_wire("forbidden", 403, code, None)
}
