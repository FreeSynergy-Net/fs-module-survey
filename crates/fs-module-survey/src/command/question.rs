//! `survey.question.add`, `survey.question.update`, `survey.question.move`, `survey.question.remove` – draft only.
//!
//! Pattern: Command.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Stamped;
use fs_objects::v5::codec::{get_id, id_value};
use fs_objects::v5::{Conn, new_id};
use fs_types::ObjectId;

use super::args::{Args, changed, draft, record};
use super::question_args::{apply, known};
use super::unit::Script;
use crate::kind::Question;
use crate::refuse::bad;
use crate::store::{layer, put_question, question, set_positions, survey_of_question};

/// The question ids of a survey, in order.
async fn order(c: &Conn<'_>, survey: ObjectId) -> Result<Vec<ObjectId>, Refusal> {
    let sql = "SELECT id FROM survey_question WHERE survey = ? ORDER BY position";
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    rows.iter().map(|r| get_id(r, 0).map_err(layer)).collect()
}

/// The draft survey of the question the command is about.
pub(super) async fn of_record(
    c: &Conn<'_>,
    sent: &Stamped,
) -> Result<(ObjectId, ObjectId), Refusal> {
    let id = record(sent)?;
    let survey = survey_of_question(c, id).await?;
    draft(c, survey).await?;
    changed(c, sent, survey, None).await?;
    Ok((survey, id))
}

/// The record is the survey; the answer names the new question.
pub(super) struct Add;
impl Script for Add {
    const KEY: &'static str = "surveys.question.add";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let survey = record(sent)?;
        draft(c, survey).await?;
        let args = Args::of(sent, known)?;
        let kind = args.get("kind").ok_or_else(|| bad("kind-missing"))?;
        let empty = Question {
            kind: kind.to_owned(),
            ..Question::default()
        };
        let q = apply(empty, &args)?;
        let position = i64::try_from(order(c, survey).await?.len()).map_err(|_| bad("too-many"))?;
        let id = new_id(sent.at().millis()).map_err(layer)?;
        changed(c, sent, survey, None).await?;
        put_question(c, survey, id, position, &q).await?;
        Ok(id)
    }
}

pub(super) struct Update;
impl Script for Update {
    const KEY: &'static str = "surveys.question.update";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (survey, id) = of_record(c, sent).await?;
        // The kind of a question never changes.
        let args = Args::of(sent, |n| n != "kind" && known(n))?;
        let q = apply(question(c, id).await?, &args)?;
        let position = order(c, survey).await?.iter().position(|x| *x == id);
        let position = i64::try_from(position.unwrap_or(0)).map_err(|_| bad("too-many"))?;
        put_question(c, survey, id, position, &q).await?;
        Ok(id)
    }
}

pub(super) struct Move;
impl Script for Move {
    const KEY: &'static str = "surveys.question.move";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (survey, id) = of_record(c, sent).await?;
        let args = Args::of(sent, |n| n == "position")?;
        let mut all = order(c, survey).await?;
        let to = args
            .number("position")?
            .and_then(|p| usize::try_from(p).ok())
            .filter(|p| (1..=all.len()).contains(p))
            .ok_or_else(|| bad("position-out-of-range"))?;
        all.retain(|x| *x != id);
        all.insert(to - 1, id);
        set_positions(c, &all).await?;
        Ok(id)
    }
}

pub(super) struct Remove;
impl Script for Remove {
    const KEY: &'static str = "surveys.question.remove";
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal> {
        let (survey, id) = of_record(c, sent).await?;
        Args::of(sent, |_| false)?;
        c.exec(
            "DELETE FROM survey_question WHERE id = ?",
            vec![id_value(id)],
        )
        .await
        .map_err(layer)?;
        set_positions(c, &order(c, survey).await?).await?;
        Ok(id)
    }
}
