//! `survey.invite`, `survey.widen`, `survey.allow-ai`.
//!
//! Pattern: Command. Rights (creator only) are the rules' job (`crate::rules`), not these.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{boolean, id_value};
use fs_types::{BasicValue, ObjectId, Reference};

use super::args::{Args, changed, record};
use super::unit::Script;
use crate::ports::Ports;
use crate::refuse::{bad, conflict, forbidden};
use crate::rules::in_person;
use crate::state::SurveyState;
use crate::store::{add_tokens, is_invited, layer, record_invited, survey};
use crate::way::{self, Class};

/// Invite people (`person.<n>`). A way that issues tokens delivers one to each new invitee and keeps only its hash. One
/// invitee who may not take part, or one delivery that fails, refuses the whole call: nothing is kept.
pub(super) struct Invite(pub(super) Ports);
impl Script for Invite {
    const KEY: &'static str = "surveys.invite";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        let args = Args::of(sent, |n| n.starts_with("person."))?;
        let row = survey(c, id).await?;
        if row.state != SurveyState::Open {
            return Err(conflict("survey-is-not-open"));
        }
        let ways = way::standard();
        let way = ways.get(&row.way).ok_or_else(|| bad("way-unknown"))?;
        let mut tokens = Vec::new();
        for (_, typed) in args.names() {
            let person = Reference::parse(typed)
                .map_err(|_| bad("person-is-no-reference"))?
                .canonical();
            let person = person.as_str();
            if person.is_empty() {
                return Err(bad("person-is-no-reference"));
            }
            if is_invited(c, id, person).await? {
                continue;
            }
            let class = self.0.class_of(person);
            if class == Class::Ai && !row.ai_allowed {
                return Err(forbidden("ai-not-allowed"));
            }
            record_invited(c, id, person).await?;
            if way.issues_tokens() {
                let token = fs_ballot::random::token()
                    .map_err(|_| Refusal::from_wire("unavailable", 503, "no-randomness", None))?;
                self.0.delivery.deliver(person, id, &token).map_err(|_| {
                    Refusal::from_wire("unavailable", 503, "token-not-delivered", None)
                })?;
                tokens.push((fs_ballot::hash_token(&token), class));
            }
        }
        if !tokens.is_empty() {
            add_tokens(c, id, tokens).await?;
        }
        changed(c, sent, id, None).await?;
        Ok(id)
    }
}

/// Refuses: no way has an electorate that can be widened yet, and a widen that widens nothing would only release the
/// box at a moment the creator picks. It writes and releases NOTHING. The body comes back with the first electorate that
/// can grow, and with the rule "the electorate after is strictly larger".
pub(super) struct Widen;
impl Script for Widen {
    const KEY: &'static str = "surveys.widen";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        Args::of(sent, |_| false)?;
        let row = survey(c, id).await?;
        if row.state != SurveyState::Open {
            return Err(conflict("survey-is-not-open"));
        }
        if row.admits_locked {
            return Err(conflict("admits-locked"));
        }
        Err(conflict("nothing-to-widen"))
    }
}

/// `allowed` = `yes` or `no`, in a draft or open survey. HUMAN ONLY: a bot, a run, or a sender not proven a person, is
/// refused.
pub(super) struct AllowAi(pub(super) Ports);
impl Script for AllowAi {
    const KEY: &'static str = "surveys.allow-ai";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        let args = Args::of(sent, |n| n == "allowed")?;
        if args.get("allowed").is_none() {
            return Err(bad("allowed-missing"));
        }
        let allowed = args.yes("allowed")?;
        let person = sent.who().person().id.canonical();
        if !in_person(sent.who()) || (allowed && self.0.class_of(&person) != Class::Person) {
            return Err(forbidden("not-a-person"));
        }
        let row = survey(c, id).await?;
        if row.ai_locked {
            return Err(conflict("ai-locked"));
        }
        if !matches!(row.state, SurveyState::Draft | SurveyState::Open) {
            return Err(conflict("survey-step-not-possible"));
        }
        changed(c, sent, id, None).await?;
        let sql = "UPDATE survey_survey SET ai_allowed = ? WHERE id = ?";
        c.exec(sql, vec![boolean(allowed), id_value(id)])
            .await
            .map_err(layer)?;
        Ok(id)
    }
}
