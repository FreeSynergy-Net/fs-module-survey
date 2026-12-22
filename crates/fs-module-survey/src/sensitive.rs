//! Which categories of a survey are sensitive personal data (they need an encrypted store).
//!
//! Pattern: Specification – the list is data (`defaults/sensitive-categories.txt`), the question "is this one sensitive?" is asked of the object.

use std::collections::BTreeSet;

/// A category in the form that is compared: trimmed, ASCII-lowercase, a DPV IRI reduced to its local name, without a known prefix (`dpv-pd:`, `dpv:`, `pd:`), so
/// `Health`, `pd:health` and `dpv:Health` are the same category. Categories are free text until the survey sheet makes them a
/// choice list; until then a spelling must not get past the check.
fn normal(category: &str) -> String {
    let lower = category.trim().to_ascii_lowercase();
    // The canonical DPV form is a full IRI (`https://w3id.org/dpv/pd#Health`, also `http://`): its local name is the category.
    if ["https://w3id.org/dpv", "http://w3id.org/dpv"]
        .iter()
        .any(|ns| lower.starts_with(ns))
    {
        return lower
            .rsplit(['#', '/'])
            .next()
            .unwrap_or_default()
            .to_owned();
    }
    for prefix in ["dpv-pd:", "dpv:", "pd:"] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            return rest.trim().to_owned();
        }
    }
    lower
}

/// The categories that count as sensitive personal data.
#[derive(Clone, Debug)]
pub struct Sensitive(BTreeSet<String>);

impl Sensitive {
    /// The shipped default list.
    #[must_use]
    pub fn shipped() -> Self {
        Self::parse(include_str!("../defaults/sensitive-categories.txt"))
    }

    /// One name per line; blank lines and lines starting with `#` are skipped.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        Self(
            text.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .map(normal)
                .collect(),
        )
    }

    /// Whether `category` is on the list.
    #[must_use]
    pub fn holds(&self, category: &str) -> bool {
        self.0.contains(&normal(category))
    }
}
