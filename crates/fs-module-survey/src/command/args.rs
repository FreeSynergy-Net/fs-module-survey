//! Reading the arguments of a command.
//!
//! Pattern: Adapter – flat named texts to typed values; an unknown or doubled name is refused.

use std::collections::BTreeMap;

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::codec::parse_id;
use fs_objects::v5::{Conn, envelope};
use fs_types::{ObjectId, Revision};

use crate::refuse::{bad, conflict, not_found};
use crate::state::SurveyState;
use crate::store::{SurveyRow, layer, survey};

pub(super) struct Args<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Args<'a> {
    /// The arguments, all of which `known` accepts.
    pub(super) fn of(sent: &'a Stamped, known: fn(&str) -> bool) -> Result<Self, Refusal> {
        let mut out = BTreeMap::new();
        for a in &sent.command().what.args {
            if !known(&a.path) {
                return Err(bad("argument-unknown"));
            }
            if out.insert(a.path.as_str(), a.text.as_str()).is_some() {
                return Err(bad("argument-twice"));
            }
        }
        Ok(Self(out))
    }

    pub(super) fn get(&self, name: &str) -> Option<&'a str> {
        self.0.get(name).copied()
    }

    pub(super) fn number(&self, name: &str) -> Result<Option<i64>, Refusal> {
        self.get(name)
            .map(|t| t.parse().map_err(|_| bad("argument-not-a-number")))
            .transpose()
    }

    /// Missing or `no` is false, `yes` is true, anything else is refused.
    pub(super) fn yes(&self, name: &str) -> Result<bool, Refusal> {
        match self.get(name) {
            None | Some("no") => Ok(false),
            Some("yes") => Ok(true),
            Some(_) => Err(bad("argument-not-yes-or-no")),
        }
    }

    pub(super) fn names(&self) -> impl Iterator<Item = (&'a str, &'a str)> {
        self.0.iter().map(|(k, v)| (*k, *v))
    }
}

/// The record of the command.
pub(super) fn record(sent: &Stamped) -> Result<ObjectId, Refusal> {
    let text = sent
        .command()
        .what
        .record
        .as_deref()
        .ok_or_else(not_found)?;
    parse_id(text.strip_prefix("urn:uuid:").unwrap_or(text)).ok_or_else(not_found)
}

/// The revision to compare with: what the caller saw, else what the row says now.
pub(super) async fn expected(
    c: &Conn<'_>,
    sent: &Stamped,
    id: ObjectId,
) -> Result<Revision, Refusal> {
    if let Some(seen) = &sent.command().what.expect {
        return seen
            .wire()
            .parse()
            .map(Revision)
            .map_err(|_| bad("expect-not-a-revision"));
    }
    let state = envelope::state(c, id).await.map_err(layer)?;
    Ok(Revision(state.ok_or_else(not_found)?.rev))
}

/// Bump the revision of a survey (compare-and-set).
pub(super) async fn changed(
    c: &Conn<'_>,
    sent: &Stamped,
    id: ObjectId,
    name: Option<&str>,
) -> Result<(), Refusal> {
    let seen = expected(c, sent, id).await?;
    envelope::bump(c, id, seen, name, sent.at().millis())
        .await
        .map(drop)
        .map_err(layer)
}

/// A live survey that is still a draft.
pub(super) async fn draft(c: &Conn<'_>, id: ObjectId) -> Result<SurveyRow, Refusal> {
    let row = survey(c, id).await?;
    if row.state != SurveyState::Draft {
        return Err(conflict("survey-is-no-draft"));
    }
    Ok(row)
}
