//! The list of the ways in.
//!
//! Pattern: Registry – the only place that names them.

use super::{Participation, Ways, anonymous_once, anonymous_open, named, public};

/// The registry with the ways of this module.
#[must_use]
pub fn standard() -> Ways {
    let mut ways = Ways::new();
    let entries: [Box<dyn Participation>; 4] = [
        Box::new(named::Named),
        Box::new(anonymous_open::AnonymousOpen),
        Box::new(anonymous_once::AnonymousOnce),
        Box::new(public::Public),
    ];
    for entry in entries {
        // The keys are constants and differ (test `four_ways`).
        let _ = ways.register(entry);
    }
    ways
}
