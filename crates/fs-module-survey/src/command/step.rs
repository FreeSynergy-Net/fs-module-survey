//! `survey.publish`, `survey.close`, `survey.reopen`, `survey.archive`.
//!
//! Pattern: Command over the State machine of [`crate::state`]. DS-4 adds the release of the ballot box at close.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{id_value, int, text};
use fs_types::ObjectId;

use super::args::{Args, changed, record};
use super::question_args::check;
use super::unit::Script;
use crate::kind::standard;
use crate::refuse::conflict;
use crate::state::{Step, transition};
use crate::store::{SurveyRow, layer, questions, survey};

/// What must hold to publish. Only `named` surveys open until DS-4 brings the ways in with their smallest group:
/// nothing that promises anonymity may open without the object that keeps the promise.
async fn publishable(c: &Conn<'_>, id: ObjectId, row: &SurveyRow) -> Result<(), Refusal> {
    if row.way != "named" {
        return Err(conflict("way-not-built-yet"));
    }
    let all = questions(c, id).await?;
    if all.is_empty() {
        return Err(conflict("survey-needs-a-question"));
    }
    let kinds = standard();
    all.iter().try_for_each(|q| check(&kinds, q))
}

async fn go(c: &Conn<'_>, sent: &Stamped, step: Step) -> Result<ObjectId, Refusal> {
    let id = record(sent)?;
    Args::of(sent, |_| false)?;
    let row = survey(c, id).await?;
    let to = transition(row.state, step)?;
    if step == Step::Publish {
        publishable(c, id, &row).await?;
    }
    changed(c, sent, id, None).await?;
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
step!(Publish, "survey.publish");
step!(Close, "survey.close");
step!(Reopen, "survey.reopen");
step!(Archive, "survey.archive");
