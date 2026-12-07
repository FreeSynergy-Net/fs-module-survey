//! Tokens, invitations and the sheets of kept persons.
//!
//! Pattern: Repository.

use fs_interfaces::module::Refusal;
use fs_objects::v5::codec::{boolean, get_id, get_text, id_value, int, opt_int, opt_text, text};
use fs_objects::v5::{Conn, new_id};
use fs_types::ObjectId;

use super::boxed::Sheet;
use super::layer;
use super::tables::ANSWER_MARK;
use super::tables_box::{INVITED, RESPONSE, TOKEN};
use crate::way::Class;

pub(crate) async fn token_class(
    c: &Conn<'_>,
    survey: ObjectId,
    hash: &str,
) -> Result<Option<Class>, Refusal> {
    let sql = "SELECT class FROM survey_token WHERE survey = ? AND hash = ?";
    let rows = c
        .query(sql, vec![id_value(survey), text(hash)])
        .await
        .map_err(layer)?;
    rows.first()
        .map(|r| get_text(r, 0).map(|w| Class::of(&w)).map_err(layer))
        .transpose()
}

pub(crate) async fn spend(c: &Conn<'_>, survey: ObjectId, hash: &str) -> Result<(), Refusal> {
    let sql = "DELETE FROM survey_token WHERE survey = ? AND hash = ?";
    c.exec(sql, vec![id_value(survey), text(hash)])
        .await
        .map_err(layer)?;
    Ok(())
}

/// Add hashes and rewrite the list sorted: the row order says nothing about who was invited when.
pub(crate) async fn add_tokens(
    c: &Conn<'_>,
    survey: ObjectId,
    new: Vec<(String, Class)>,
) -> Result<(), Refusal> {
    let sql = "SELECT hash, class FROM survey_token WHERE survey = ?";
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    let mut all = new;
    for r in &rows {
        let hash = get_text(r, 0).map_err(layer)?;
        all.push((hash, Class::of(&get_text(r, 1).map_err(layer)?)));
    }
    all.sort_by(|a, b| a.0.cmp(&b.0));
    let sql = "DELETE FROM survey_token WHERE survey = ?";
    c.exec(sql, vec![id_value(survey)]).await.map_err(layer)?;
    for (hash, class) in all {
        let row = vec![id_value(survey), text(&hash), text(class.word())];
        c.insert(&TOKEN, row).await.map_err(layer)?;
    }
    Ok(())
}

pub(crate) async fn is_invited(
    c: &Conn<'_>,
    survey: ObjectId,
    person: &str,
) -> Result<bool, Refusal> {
    let sql = "SELECT person FROM survey_invited WHERE survey = ? AND person = ?";
    let rows = c
        .query(sql, vec![id_value(survey), text(person)])
        .await
        .map_err(layer)?;
    Ok(!rows.is_empty())
}

pub(crate) async fn record_invited(
    c: &Conn<'_>,
    survey: ObjectId,
    person: &str,
) -> Result<(), Refusal> {
    c.insert(&INVITED, vec![id_value(survey), text(person)])
        .await
        .map_err(layer)
}

/// The sheet of a kept person: a new one replaces the one of the same sort; submitting drops the draft.
pub(crate) async fn keep(
    c: &Conn<'_>,
    survey: ObjectId,
    person: &str,
    (class, submitted, stage): (Class, bool, u16),
    sheet: &Sheet,
    now: i64,
) -> Result<(), Refusal> {
    let sql = "SELECT id FROM survey_response WHERE survey = ? AND person = ? \
               AND (submitted = ? OR submitted = 0)";
    let values = vec![id_value(survey), text(person), boolean(submitted)];
    for r in &c.query(sql, values).await.map_err(layer)? {
        let id = get_id(r, 0).map_err(layer)?;
        for sql in [
            "DELETE FROM survey_answer_mark WHERE response = ?",
            "DELETE FROM survey_response WHERE id = ?",
        ] {
            c.exec(sql, vec![id_value(id)]).await.map_err(layer)?;
        }
    }
    let id = new_id(now).map_err(layer)?;
    let row = vec![
        id_value(id),
        id_value(survey),
        text(person),
        text(class.word()),
        boolean(submitted),
        int(i64::from(stage)),
    ];
    c.insert(&RESPONSE, row).await.map_err(layer)?;
    for (question, answer) in sheet {
        let question = fs_objects::v5::codec::parse_id(question)
            .ok_or_else(crate::refuse::not_found)?;
        for (position, m) in (0_i64..).zip(&answer.0) {
            let row = vec![
                id_value(id),
                id_value(question),
                int(position),
                opt_text(m.option.as_deref()),
                opt_int(m.weight.map(i64::from)),
                opt_text(m.text.as_deref()),
            ];
            c.insert(&ANSWER_MARK, row).await.map_err(layer)?;
        }
    }
    Ok(())
}
