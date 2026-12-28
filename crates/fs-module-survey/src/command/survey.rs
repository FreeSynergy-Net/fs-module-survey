//! `survey.create`, `survey.update`, `survey.classify`.
//!
//! Pattern: Command.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::codec::{boolean, id_value, int, opt_text, text};
use fs_objects::v5::{Conn, envelope, new_id};
use fs_types::ObjectId;

use super::args::{Args, changed, draft, record};
use super::unit::Script;
use crate::refuse::{bad, conflict};
use crate::sensitive::Sensitive;
use crate::state::SurveyState;
use crate::store::{CATEGORY, Encryption, SURVEY, Store, SurveyRow, layer, survey};
use crate::way;

/// The only leaf `admits` takes until a foreign leaf can be answered (OE-6).
const INVITED: &str = "survey.invited";

fn known(name: &str) -> bool {
    matches!(name, "name" | "way" | "min_group" | "admits")
}

/// `row` with what the arguments say; an empty `admits` clears it.
fn apply(mut row: SurveyRow, args: &Args<'_>) -> Result<SurveyRow, Refusal> {
    if let Some(name) = args.get("name") {
        name.clone_into(&mut row.name);
    }
    if let Some(way) = args.get("way") {
        way.clone_into(&mut row.way);
    }
    if let Some(n) = args.number("min_group")? {
        row.min_group = u16::try_from(n)
            .map_err(|_| bad("min-group-out-of-range"))?
            .into();
    }
    if let Some(a) = args.get("admits") {
        if row.admits_locked {
            return Err(conflict("admits-locked"));
        }
        row.admits = (!a.is_empty()).then(|| a.to_owned());
    }
    if row.name.trim().is_empty() {
        return Err(bad("survey-needs-a-name"));
    }
    let ways = way::standard();
    let way = ways.get(&row.way).ok_or_else(|| bad("way-unknown"))?;
    // A design below the smallest group of its way is refused.
    if way.floor().is_some_and(|f| row.min_group < i64::from(f)) {
        return Err(bad("min-group-below-the-floor"));
    }
    if row.admits.as_deref().is_some_and(|a| a != INVITED) {
        return Err(bad("admits-takes-only-survey-invited"));
    }
    Ok(row)
}

async fn put(c: &Conn<'_>, id: ObjectId, row: &SurveyRow, now: i64) -> Result<(), Refusal> {
    let values = vec![
        id_value(id),
        text(&row.name),
        text(&row.way),
        int(row.min_group),
        opt_text(row.admits.as_deref()),
        text(row.state.word()),
        int(row.created),
        int(now),
        boolean(row.ai_allowed),
        boolean(row.ai_locked),
        boolean(row.admits_locked),
        int(i64::from(row.stage)),
    ];
    c.upsert(&SURVEY, &["id"], values).await.map_err(layer)
}

pub(super) struct Create;
impl Script for Create {
    const KEY: &'static str = "surveys.create";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        // The two locks narrow only, and only at creation (module C sets them).
        let args = Args::of(sent, |n| {
            known(n) || matches!(n, "ai_locked" | "admits_locked")
        })?;
        // `way` is a promise to the people asked: never defaulted.
        if args.get("way").is_none() {
            return Err(bad("way-missing"));
        }
        let now = sent.at().millis();
        let empty = SurveyRow {
            name: String::new(),
            way: String::new(),
            min_group: 3,
            admits: None,
            state: SurveyState::Draft,
            created: now,
            ai_allowed: false,
            ai_locked: false,
            admits_locked: false,
            stage: 0,
        };
        let mut row = apply(empty, &args)?;
        row.ai_locked = args.yes("ai_locked")?;
        row.admits_locked = args.yes("admits_locked")?;
        let id = new_id(now).map_err(layer)?;
        envelope::insert(c, id, "Survey", &row.name, sent.who().person(), now)
            .await
            .map_err(layer)?;
        put(c, id, &row, now).await?;
        Ok(id)
    }
}

pub(super) struct Update;
impl Script for Update {
    const KEY: &'static str = "surveys.update";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        let row = apply(draft(c, id).await?, &Args::of(sent, known)?)?;
        changed(c, sent, id, Some(&row.name)).await?;
        put(c, id, &row, sent.at().millis()).await?;
        Ok(id)
    }
}

pub(super) struct Classify;
impl Script for Classify {
    const KEY: &'static str = "surveys.classify";
    fn admits_store(&self, store: &Store, sent: &Stamped) -> Result<(), Refusal> {
        let sensitive = Sensitive::shipped();
        let args = Args::of(sent, |n| n.starts_with("category."))?;
        let any = args.names().any(|(_, category)| sensitive.holds(category));
        if any && store.encryption() != Encryption::Key {
            return Err(conflict("encryption-required"));
        }
        Ok(())
    }
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let id = record(sent)?;
        survey(c, id).await?;
        let args = Args::of(sent, |n| n.starts_with("category."))?;
        changed(c, sent, id, None).await?;
        c.exec(
            "DELETE FROM survey_category WHERE survey = ?",
            vec![id_value(id)],
        )
        .await
        .map_err(layer)?;
        let mut done = std::collections::BTreeSet::new();
        for (_, category) in args.names() {
            if !category.trim().is_empty() && done.insert(category) {
                c.insert(&CATEGORY, vec![id_value(id), text(category)])
                    .await
                    .map_err(layer)?;
            }
        }
        Ok(id)
    }
}
