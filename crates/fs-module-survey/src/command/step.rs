//! `survey.publish`, `survey.close`, `survey.reopen`, `survey.archive`.
//!
//! Pattern: Command over the State machine of [`crate::state`]. Close releases the ballot box.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{id_value, int, text};
use fs_types::ObjectId;

use super::args::{Args, changed, record};
use super::question_args::check;
use super::unit::Script;
use crate::condition::well_made;
use crate::kind::standard;
use crate::refuse::conflict;
use crate::state::{Step, transition};
use crate::store::{SurveyRow, boxed, conditions, layer, questions, survey};
use crate::way::{self, Participation};

/// What must hold to publish: the way is built (nothing that promises anonymity opens without the object that keeps the
/// promise), the questions are well made and every condition still names what stands before it (a question may have been
/// moved, removed or changed since `survey.logic.set`).
async fn publishable(c: &Conn<'_>, id: ObjectId, row: &SurveyRow) -> Result<(), Refusal> {
    if !way::standard()
        .get(&row.way)
        .is_some_and(Participation::built)
    {
        return Err(conflict("way-not-built-yet"));
    }
    let all = questions(c, id).await?;
    if all.is_empty() {
        return Err(conflict("survey-needs-a-question"));
    }
    let kinds = standard();
    all.iter().try_for_each(|q| check(&kinds, q))?;
    let when = conditions(c, id).await?;
    for (i, q) in all.iter().enumerate() {
        if let Some(spec) = when.get(&q.id) {
            well_made(spec, &all[..i], &kinds)?;
        }
    }
    Ok(())
}

/// Whether a survey of this way may be opened again after a close: only a way that is known and has no box. A box is
/// released ONCE per survey; a second round would release the sheets since the last close, a group the creator picks.
fn may_reopen(row: &SurveyRow) -> bool {
    way::standard()
        .get(&row.way)
        .is_some_and(|w| w.floor().is_none())
}

/// Release the box of a survey at its present stage. A way without a floor has no box; the smallest group is never
/// below the floor of the way, whatever the row says. Only close calls this.
async fn release_box(c: &Conn<'_>, id: ObjectId, row: &SurveyRow) -> Result<(), Refusal> {
    let Some(floor) = way::standard().get(&row.way).and_then(Participation::floor) else {
        return Ok(());
    };
    let min = u16::try_from(row.min_group).unwrap_or(u16::MAX).max(floor);
    boxed::release(c, id, row.stage, min).await
}

async fn go(c: &Conn<'_>, sent: &Stamped, step: Step) -> Result<ObjectId, Refusal> {
    let id = record(sent)?;
    Args::of(sent, |_| false)?;
    let row = survey(c, id).await?;
    let to = transition(row.state, step)?;
    if step == Step::Publish {
        publishable(c, id, &row).await?;
    }
    if step == Step::Reopen && !may_reopen(&row) {
        return Err(conflict("box-was-released"));
    }
    changed(c, sent, id, None).await?;
    if step == Step::Close {
        release_box(c, id, &row).await?;
    }
    let sql = "UPDATE survey_survey SET state = ?, updated = ? WHERE id = ?";
    let values = vec![text(to.word()), int(sent.at().millis()), id_value(id)];
    c.exec(sql, values).await.map_err(layer)?;
    Ok(id)
}

macro_rules! step {
    ($name:ident, $key:literal) => {
        pub(super) struct $name;
        impl Script for $name {
            const KEY: &'static str = $key;
            async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
                go(c, sent, Step::$name).await
            }
        }
    };
}
step!(Publish, "surveys.publish");
step!(Close, "surveys.close");
step!(Reopen, "surveys.reopen");
step!(Archive, "surveys.archive");
