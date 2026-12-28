//! The life cycle of a survey.
//!
//! Pattern: State – a closed set of states and steps with ONE transition function; anything else is refused.

use fs_interfaces::module::Refusal;

use crate::refuse::conflict;

/// Where a survey stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurveyState {
    /// Being designed.
    Draft,
    /// Takes answers.
    Open,
    /// Takes no answers.
    Closed,
    /// Put away.
    Archived,
}

/// A step of the life cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// draft -> open.
    Publish,
    /// open -> closed.
    Close,
    /// closed -> open.
    Reopen,
    /// closed -> archived.
    Archive,
}

/// The stored words, in the order of the states.
pub const STATES: &[&str] = &["draft", "open", "closed", "archived"];
const ALL: [SurveyState; 4] = [
    SurveyState::Draft,
    SurveyState::Open,
    SurveyState::Closed,
    SurveyState::Archived,
];

impl SurveyState {
    /// The stored word.
    #[must_use]
    pub fn word(self) -> &'static str {
        STATES[self as usize]
    }

    /// The state of a stored word.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        ALL.into_iter().find(|s| s.word() == word)
    }
}

/// The one transition function.
///
/// # Errors
/// `conflict`: the step does not start here.
pub fn transition(from: SurveyState, step: Step) -> Result<SurveyState, Refusal> {
    use SurveyState::{Archived, Closed, Draft, Open};
    match (from, step) {
        (Draft, Step::Publish) | (Closed, Step::Reopen) => Ok(Open),
        (Open, Step::Close) => Ok(Closed),
        (Closed, Step::Archive) => Ok(Archived),
        _ => Err(conflict("survey-step-not-possible")),
    }
}

impl SurveyState {
    /// The commands a creator is offered on a survey in this state; the door strikes what the rules deny.
    #[must_use]
    pub fn offers(self) -> &'static [&'static str] {
        match self {
            Self::Draft => &["surveys.update", "surveys.publish", "surveys.delete"],
            Self::Open => &["surveys.close"],
            Self::Closed => &["surveys.reopen", "surveys.archive"],
            Self::Archived => &["surveys.delete"],
        }
    }
}
