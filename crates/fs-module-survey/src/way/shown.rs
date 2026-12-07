//! What was shown at the door.
//!
//! Pattern: Value Object – closed; `Debug` never prints a token.

use std::fmt;

use super::TokenHash;

/// A person or an AI. Closed: two lanes, two totals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A person.
    Person,
    /// An AI, or nobody who is proven a person.
    Ai,
}

impl Class {
    /// The stored word.
    #[must_use]
    pub fn word(self) -> &'static str {
        if self == Self::Person { "person" } else { "ai" }
    }

    /// Only the stored word `person` is a person.
    #[must_use]
    pub fn of(word: &str) -> Self {
        if word == "person" {
            Self::Person
        } else {
            Self::Ai
        }
    }
}

/// A one-time token as the respondent sent it.
pub struct Token(String);

impl Token {
    /// The token of an argument.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// What the box keeps of it.
    #[must_use]
    pub fn hash(&self) -> TokenHash {
        fs_ballot::hash_token(&self.0)
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(..)")
    }
}

/// What was shown.
#[derive(Debug)]
#[non_exhaustive]
pub enum Shown {
    /// The sender of the command, proven by the connection; `class` was asked by the door.
    Sender {
        /// The person.
        person: String,
        /// Person or AI.
        class: Class,
    },
    /// A token that was issued for this survey.
    Token(Token),
    /// Nothing but the respondent's own word on "are you an AI?" (`None` = not answered).
    Word {
        /// The word.
        ai: Option<bool>,
    },
}
