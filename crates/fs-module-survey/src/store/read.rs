//! Reading rows back, inside the unit of work of a command. A survey in the trash is not found.
//!
//! Pattern: Repository.

use fs_interfaces::module::Refusal;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{
    get_bool, get_id, get_int, get_opt_int, get_opt_text, get_text, id_value,
};
use fs_types::ObjectId;

use super::layer;
use crate::kind::{Choice, Limits, Question};
use crate::refuse::not_found;
use crate::state::SurveyState;

/// What the commands need of a survey row.
pub(crate) struct SurveyRow {
    pub name: String,
    pub way: String,
    pub min_group: i64,
    pub admits: Option<String>,
    pub state: SurveyState,
    pub created: i64,
    pub ai_allowed: bool,
    pub ai_locked: bool,
    pub admits_locked: bool,
    pub stage: u16,
}

pub(crate) async fn survey(c: &Conn<'_>, id: ObjectId) -> Result<SurveyRow, Refusal> {
    let sql = "SELECT s.name, s.way, s.min_group, s.admits, s.state, s.created, \
               s.ai_allowed, s.ai_locked, s.admits_locked, s.stage FROM survey_survey s \
               JOIN objects o ON o.id = s.id WHERE s.id = ? AND o.deleted IS NULL";
    let rows = c.query(sql, vec![id_value(id)]).await.map_err(layer)?;
    let r = rows.first().ok_or_else(not_found)?;
    let read = || -> fs_objects::v5::Result<(SurveyRow, String)> {
        let word = get_text(r, 4)?;
        let row = SurveyRow {
            name: get_text(r, 0)?,
            way: get_text(r, 1)?,
            min_group: get_int(r, 2)?,
            admits: get_opt_text(r, 3)?,
            state: SurveyState::Draft,
            created: get_int(r, 5)?,
            ai_allowed: get_bool(r, 6)?,
            ai_locked: get_bool(r, 7)?,
            admits_locked: get_bool(r, 8)?,
            // A damaged number never lowers a stage into an earlier one.
            stage: u16::try_from(get_int(r, 9)?).unwrap_or(u16::MAX),
        };
        Ok((row, word))
    };
    let (mut row, word) = read().map_err(layer)?;
    row.state = SurveyState::of(&word)
        .ok_or_else(|| Refusal::from_wire("unavailable", 503, "store-damaged", None))?;
    Ok(row)
}

/// The survey a question belongs to.
pub(crate) async fn survey_of_question(c: &Conn<'_>, id: ObjectId) -> Result<ObjectId, Refusal> {
    let sql = "SELECT survey FROM survey_question WHERE id = ?";
    let rows = c.query(sql, vec![id_value(id)]).await.map_err(layer)?;
    get_id(rows.first().ok_or_else(not_found)?, 0).map_err(layer)
}

async fn options(c: &Conn<'_>, question: ObjectId) -> Result<Vec<Choice>, Refusal> {
    let sql = "SELECT choice, label FROM survey_option WHERE question = ? ORDER BY position";
    let rows = c
        .query(sql, vec![id_value(question)])
        .await
        .map_err(layer)?;
    rows.iter()
        .map(|r| {
            Ok(Choice {
                id: get_text(r, 0).map_err(layer)?,
                label: get_text(r, 1).map_err(layer)?,
            })
        })
        .collect()
}

/// The questions of a survey, in order.
pub(crate) async fn questions(c: &Conn<'_>, survey: ObjectId) -> Result<Vec<Question>, Refusal> {
    let sql = "SELECT id FROM survey_question WHERE survey = ? ORDER BY position";
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    let mut out = Vec::with_capacity(rows.len());
    for r in &rows {
        out.push(question(c, get_id(r, 0).map_err(layer)?).await?);
    }
    Ok(out)
}

pub(crate) async fn question(c: &Conn<'_>, id: ObjectId) -> Result<Question, Refusal> {
    let sql = "SELECT kind, title, required, low, high FROM survey_question WHERE id = ?";
    let rows = c.query(sql, vec![id_value(id)]).await.map_err(layer)?;
    let r = rows.first().ok_or_else(not_found)?;
    let read = || -> fs_objects::v5::Result<Question> {
        Ok(Question {
            id: fs_objects::v5::codec::id_text(id),
            kind: get_text(r, 0)?,
            title: get_text(r, 1)?,
            required: get_bool(r, 2)?,
            limits: Limits {
                min: get_opt_int(r, 3)?,
                max: get_opt_int(r, 4)?,
            },
            options: Vec::new(),
        })
    };
    let mut q = read().map_err(layer)?;
    q.options = options(c, id).await?;
    Ok(q)
}
