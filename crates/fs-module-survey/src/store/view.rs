//! What the pages read: the lines of the list, the number of answers, the named sheets. Only reads; a survey in the trash is
//! not found.
//!
//! Pattern: Repository (read side). No row read here holds a person, a token or a time of an anonymous answer; the person of a
//! named response is never selected.

use fs_interfaces::module::Refusal;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{
    get_id, get_int, get_opt_int, get_opt_text, get_text, id_text, id_value,
};
use fs_types::ObjectId;

use super::boxed::Sheet;
use super::layer;
use crate::kind::{Answer, Mark};
use crate::state::SurveyState;
use crate::way::Class;

/// One line of the list of surveys.
pub(crate) struct Line {
    pub id: ObjectId,
    pub name: String,
    pub state: SurveyState,
    pub way: String,
}

/// The live surveys, newest first, those after `after` (the id of the last line shown) only.
pub(crate) async fn lines(c: &Conn<'_>, after: Option<ObjectId>) -> Result<Vec<Line>, Refusal> {
    let mut sql = String::from(
        "SELECT s.id, s.name, s.state, s.way FROM survey_survey s JOIN objects o ON o.id = s.id \
         WHERE o.deleted IS NULL",
    );
    let mut params = Vec::new();
    if let Some(id) = after {
        sql.push_str(" AND s.id < ?");
        params.push(id_value(id));
    }
    sql.push_str(" ORDER BY s.id DESC");
    let damaged = || Refusal::from_wire("unavailable", 503, "store-damaged", None);
    let mut out = Vec::new();
    for r in &c.query(&sql, params).await.map_err(layer)? {
        let word = get_text(r, 2).map_err(layer)?;
        out.push(Line {
            id: get_id(r, 0).map_err(layer)?,
            name: get_text(r, 1).map_err(layer)?,
            state: SurveyState::of(&word).ok_or_else(damaged)?,
            way: get_text(r, 3).map_err(layer)?,
        });
    }
    Ok(out)
}

async fn count(c: &Conn<'_>, sql: &str, survey: ObjectId) -> Result<u64, Refusal> {
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    let n = rows
        .first()
        .map_or(Ok(0), |r| get_int(r, 0))
        .map_err(layer)?;
    Ok(u64::try_from(n).unwrap_or_default())
}

/// How many sheets are in: the RELEASED sheets of the box (the rule of the smallest group holds, a sheet held back is not
/// counted) and the submitted sheets of the people a named survey keeps.
///
/// # Errors
/// `unavailable`.
pub(crate) async fn answered(c: &Conn<'_>, survey: ObjectId) -> Result<u64, Refusal> {
    let boxed =
        "SELECT COUNT(DISTINCT sheet) FROM survey_box WHERE survey = ? AND batch IS NOT NULL";
    let named = "SELECT COUNT(*) FROM survey_response WHERE survey = ? AND submitted = 1";
    Ok(count(c, boxed, survey).await? + count(c, named, survey).await?)
}

/// The submitted sheets of the people a named survey keeps, one lane. The person is not read.
///
/// # Errors
/// `unavailable`.
pub(crate) async fn named_sheets(
    c: &Conn<'_>,
    survey: ObjectId,
    class: Class,
) -> Result<Vec<Sheet>, Refusal> {
    let sql = "SELECT r.id, m.question, m.choice, m.weight, m.text FROM survey_response r \
               JOIN survey_answer_mark m ON m.response = r.id \
               WHERE r.survey = ? AND r.class = ? AND r.submitted = 1 \
               ORDER BY r.id, m.question, m.position";
    let params = vec![id_value(survey), fs_objects::v5::codec::text(class.word())];
    let mut out: Vec<(ObjectId, Sheet)> = Vec::new();
    for r in &c.query(sql, params).await.map_err(layer)? {
        let (sheet, question) = (get_id(r, 0).map_err(layer)?, get_id(r, 1).map_err(layer)?);
        let weight = get_opt_int(r, 3).map_err(layer)?;
        let mark = Mark::new(
            get_opt_text(r, 2).map_err(layer)?.as_deref(),
            weight.and_then(|w| i32::try_from(w).ok()),
            get_opt_text(r, 4).map_err(layer)?.as_deref(),
        );
        let question = id_text(question);
        if out.last().is_none_or(|(id, _)| *id != sheet) {
            out.push((sheet, Vec::new()));
        }
        let Some((_, lines)) = out.last_mut() else {
            continue;
        };
        match lines.last_mut() {
            Some((q, answer)) if *q == question => answer.0.push(mark),
            _ => lines.push((question, Answer(vec![mark]))),
        }
    }
    Ok(out.into_iter().map(|(_, sheet)| sheet).collect())
}

/// The titles of the questions of a survey, in order.
///
/// # Errors
/// `unavailable`.
pub(crate) async fn question_titles(
    c: &Conn<'_>,
    survey: ObjectId,
) -> Result<Vec<String>, Refusal> {
    let sql = "SELECT title FROM survey_question WHERE survey = ? ORDER BY position";
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    rows.iter().map(|r| get_text(r, 0).map_err(layer)).collect()
}
