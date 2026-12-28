//! `survey.response.submit` and `survey.response.save` – THE door (SECURITY).
//!
//! Pattern: Command; Template Method with fixed steps a way in cannot bend: open, what was shown, the way admits, the AI
//! rule, the electorate, the answers (only to questions that are asked), ONE write unit. Unless the entry keeps them:
//! nothing that says WHO the sender is; whether it is a person in person is read and never written,
//! and no revision or time of the survey changes.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::Conn;
use fs_types::{BasicValue, ObjectId};

use super::args::{Args, record};
use super::sheet::sheet;
use super::unit::Script;
use crate::ports::Ports;
use crate::refuse::{bad, conflict, forbidden, not_found};
use crate::rules::in_person;
use crate::state::SurveyState;
use crate::store::{
    SurveyRow, boxed, conditions, is_invited, keep, questions, spend, survey, token_class,
};
use crate::way::{self, Class, Entry, IssuedTokens, Roll, Shown, Token, TokenHash};

struct Found(Option<(TokenHash, Class)>);

impl IssuedTokens for Found {
    fn class_of(&self, token: &TokenHash) -> Option<Class> {
        self.0.as_ref().filter(|f| &f.0 == token).map(|f| f.1)
    }
}

/// Steps 1 to 5.
async fn door(
    c: &Conn<'_>,
    ports: &Ports,
    sent: &Stamped,
    id: ObjectId,
    args: &Args<'_>,
) -> Result<(SurveyRow, Entry), Refusal> {
    // An unknown (or trashed) survey and one that is not open answer the SAME: the door is no way to ask which ids exist.
    let closed = || conflict("survey-is-not-open");
    let row = survey(c, id).await.map_err(|said| {
        if said.detail() == not_found().detail() {
            closed()
        } else {
            said
        }
    })?;
    if row.state != SurveyState::Open {
        return Err(closed());
    }
    let ways = way::standard();
    let way = ways.get(&row.way).ok_or_else(|| bad("way-unknown"))?;
    // A token, or the sender: never both, and with a token nobody asks who the sender is.
    let (shown, found) = if let Some(text) = args.get("token") {
        let token = Token::new(text);
        let hash = token.hash();
        let class = token_class(c, id, &hash).await?;
        (Shown::Token(token), class.map(|class| (hash, class)))
    } else {
        let person = sent.who().person().id.canonical();
        let class = ports.class_of(&person);
        (Shown::Sender { person, class }, None)
    };
    let mut entry = way.admit(&shown, &Found(found))?;
    // A bot or a run on a person's context is not the person answering, with a token too.
    if !in_person(sent.who()) {
        entry.class = Class::Ai;
    }
    if entry.class == Class::Ai && !row.ai_allowed {
        return Err(forbidden("ai-not-allowed"));
    }
    if way.roll() == Roll::AtEachVote && row.admits.is_some() {
        // The only leaf is `survey.invited`; no sender to ask about = not admitted.
        let Shown::Sender { person, .. } = &shown else {
            return Err(forbidden("not-admitted"));
        };
        if !is_invited(c, id, person).await? {
            return Err(forbidden("not-admitted"));
        }
    }
    Ok((row, entry))
}

fn known(name: &str) -> bool {
    name == "token" || name.starts_with("answer.")
}

pub(super) struct Submit(pub(super) Ports);
impl Script for Submit {
    const KEY: &'static str = "surveys.response.submit";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        let args = Args::of(sent, known)?;
        let (row, entry) = door(c, &self.0, sent, id, &args).await?;
        let (all, when) = (questions(c, id).await?, conditions(c, id).await?);
        let sheet = sheet(&args, &all, &when, true)?;
        if let Some(hash) = &entry.spends {
            spend(c, id, hash).await?;
        }
        match &entry.keeps {
            Some(person) => {
                let head = (entry.class, true, row.stage);
                keep(c, id, person, head, &sheet, sent.at().millis()).await?;
            }
            None => boxed::add(c, id, entry.class, sheet).await?,
        }
        Ok(id)
    }
}

/// A draft: only for ways that keep the person.
pub(super) struct Save(pub(super) Ports);
impl Script for Save {
    const KEY: &'static str = "surveys.response.save";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        let args = Args::of(sent, |n| n.starts_with("answer."))?;
        let (row, entry) = door(c, &self.0, sent, id, &args).await?;
        let Some(person) = &entry.keeps else {
            return Err(forbidden("way-keeps-no-draft"));
        };
        let (all, when) = (questions(c, id).await?, conditions(c, id).await?);
        let sheet = sheet(&args, &all, &when, false)?;
        let head = (entry.class, false, row.stage);
        keep(c, id, person, head, &sheet, sent.at().millis()).await?;
        Ok(id)
    }
}
