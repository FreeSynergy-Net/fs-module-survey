//! Writing a question with its options, and the order of questions.
//!
//! Pattern: Repository.

use fs_interfaces::module::Refusal;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{boolean, id_value, int, opt_int, text};
use fs_types::ObjectId;

use super::layer;
use super::tables::{OPTION, QUESTION};
use crate::kind::Question;

/// Insert or replace one question and its options.
pub(crate) async fn put_question(
    c: &Conn<'_>,
    survey: ObjectId,
    id: ObjectId,
    position: i64,
    q: &Question,
) -> Result<(), Refusal> {
    let row = vec![
        id_value(id),
        id_value(survey),
        int(position),
        text(&q.kind),
        text(&q.title),
        boolean(q.required),
        opt_int(q.limits.min),
        opt_int(q.limits.max),
    ];
    c.upsert(&QUESTION, &["id"], row).await.map_err(layer)?;
    c.exec(
        "DELETE FROM survey_option WHERE question = ?",
        vec![id_value(id)],
    )
    .await
    .map_err(layer)?;
    for (i, o) in (0_i64..).zip(&q.options) {
        let row = vec![id_value(id), int(i), text(&o.id), text(&o.label)];
        c.insert(&OPTION, row).await.map_err(layer)?;
    }
    Ok(())
}

/// Number the questions in the order given.
pub(crate) async fn set_positions(c: &Conn<'_>, order: &[ObjectId]) -> Result<(), Refusal> {
    for (i, id) in (0_i64..).zip(order) {
        let sql = "UPDATE survey_question SET position = ? WHERE id = ?";
        c.exec(sql, vec![int(i), id_value(*id)])
            .await
            .map_err(layer)?;
    }
    Ok(())
}
