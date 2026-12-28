//! Who may run which command (SECURITY). The handlers check no rights; the wrapper of the service asks this object.
//!
//! Pattern: Strategy – the `RightsRules` of the kind Survey: `survey.create` and answering ([`ANSWERING`]) for every sender
//! with a connection the run profile let through, where the DOOR of `response.*` decides (open, way, AI rule, electorate);
//! EVERYTHING else only the creator of that survey (`not-creator`, the same answer for an unknown survey). Fail closed.
//! `survey.allow-ai` needs a person in person on top.

use std::sync::Arc;

use fs_interfaces::module::{Allowed, Ask, Caller, Context, Denied, HiddenReason, RightsRules};
use fs_kernel_decision::{Decide, Ruling};
use fs_types::BasicValue;

/// The reason when the sender did not make the survey, or there is none.
pub const NOT_CREATOR: &str = "not-creator";
/// The reason when a human-only command comes from something else.
pub const NOT_A_PERSON: &str = "not-a-person";
/// The reason when there is no connection behind the context.
pub const NO_CONNECTION: &str = "no-connection";

/// The commands of the people who answer: the rules let them through, the door decides.
pub const ANSWERING: [&str; 3] = [
    "surveys.response.submit",
    "surveys.response.save",
    "surveys.response.voluntary",
];

/// A person themselves: the actor is a person AND this is no run (a workflow step carries the person's actor).
pub(crate) fn in_person(who: &Context) -> bool {
    who.in_person()
}

/// Pattern: Strategy – who made the survey a record (a survey or one of its questions) belongs to.
pub trait Creators: Send + Sync {
    /// The person; `None` = unknown. A survey in the trash still has its creator.
    fn creator_of(&self, record: &str) -> Option<String>;
}

/// The rules of the survey module.
#[derive(Clone)]
pub struct SurveyRules {
    creators: Arc<dyn Creators>,
}

impl SurveyRules {
    /// The rules over `creators`.
    #[must_use]
    pub fn new(creators: Arc<dyn Creators>) -> Self {
        Self { creators }
    }

    fn made(&self, who: &Context, record: Option<&str>) -> bool {
        record
            .and_then(|r| self.creators.creator_of(r))
            .is_some_and(|c| c == who.person().id.canonical())
    }
}

impl Decide<Ask<'_>> for SurveyRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Ruling<Allowed, Denied> {
        if !matches!(ask.who.caller(), Caller::Connection { .. }) {
            return Ruling::No(Denied::fixed(NO_CONNECTION));
        }
        if ask.command == "surveys.create" || ANSWERING.contains(&ask.command) {
            return Ruling::Yes(Allowed::new());
        }
        if ask.command == "surveys.allow-ai" && !in_person(ask.who) {
            return Ruling::No(Denied::fixed(NOT_A_PERSON));
        }
        if self.made(ask.who, ask.record) {
            Ruling::Yes(Allowed::new())
        } else {
            Ruling::No(Denied::fixed(NOT_CREATOR))
        }
    }
}

impl RightsRules for SurveyRules {
    fn hidden(&self, who: &Context, record: &str, _field: &str) -> Option<HiddenReason> {
        (!self.made(who, Some(record))).then_some(HiddenReason::NoRight)
    }
}
