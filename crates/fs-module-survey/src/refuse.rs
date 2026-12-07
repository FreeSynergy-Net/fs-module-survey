//! The refusals of this module: a kind, a status and a code, never the text a person typed.
//!
//! Pattern: Factory Method – one place says how each refusal looks.

use fs_interfaces::module::Refusal;

/// `bad-arguments` 400.
#[must_use]
pub fn bad(code: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, code)
}

/// `conflict` 409.
#[must_use]
pub fn conflict(code: &str) -> Refusal {
    Refusal::of("conflict", 409, code)
}

/// `not-found` 404.
#[must_use]
pub fn not_found() -> Refusal {
    Refusal::of("not-found", 404, "survey-or-question-unknown")
}

/// `forbidden` 403.
#[must_use]
pub fn forbidden(code: &str) -> Refusal {
    Refusal::of("forbidden", 403, code)
}
