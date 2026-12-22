//! Which categories of a survey are sensitive personal data (they need an encrypted store).
//!
//! Pattern: Specification – the list is data (`defaults/sensitive-categories.txt`), the question "is this one sensitive?" is asked of the object.

use std::collections::BTreeSet;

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
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether `category` is on the list.
    #[must_use]
    pub fn holds(&self, category: &str) -> bool {
        self.0.contains(category.trim())
    }
}
