//! Who may run which command (SECURITY). The handlers check no rights; the wrapper of the service asks this object.
//!
//! Pattern: Strategy – the `RightsRules` of the kind Survey: `survey.create` for every sender the run profile let through;
//! EVERYTHING else only the creator of that survey (`not-creator`, the same answer for an unknown survey). Fail closed:
//! this includes `response.*` until their rule is decided. `survey.allow-ai` needs a person on top.

use std::sync::Arc;

use fs_interfaces::module::{Actor, Ask, Caller, Context, HiddenReason, RightsRules, Verdict};
use fs_types::BasicValue;

/// The reason when the sender did not make the survey, or there is none.
pub const NOT_CREATOR: &str = "not-creator";
/// The reason when a human-only command comes from something else.
pub const NOT_A_PERSON: &str = "not-a-person";
/// The reason when there is no connection behind the context.
pub const NO_CONNECTION: &str = "no-connection";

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
            .is_some_and(|c| c == who.person.id.canonical())
    }
}

impl RightsRules for SurveyRules {
    fn may(&self, ask: &Ask<'_>) -> Verdict {
        if !matches!(ask.who.caller, Caller::Connection { .. }) {
            return Verdict::deny(NO_CONNECTION);
        }
        if ask.command == "survey.create" {
            return Verdict::Allow;
        }
        if ask.command == "survey.allow-ai" && ask.who.actor != Actor::Person {
            return Verdict::deny(NOT_A_PERSON);
        }
        if self.made(ask.who, ask.record) {
            Verdict::Allow
        } else {
            Verdict::deny(NOT_CREATOR)
        }
    }

    fn hidden(&self, who: &Context, record: &str, _field: &str) -> Option<HiddenReason> {
        (!self.made(who, Some(record))).then_some(HiddenReason::NoRight)
    }
}
