//! The stored condition of a question: one row per pair of the contract's flat form (owner, path, text).
//!
//! Pattern: Repository – `ConditionSpec::to_args` writes, `ConditionSpec::from_args` reads; no form of our own.

use std::collections::BTreeMap;

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::ConditionSpec;
use fs_objects::v5::Conn;
use fs_objects::v5::codec::{get_id, get_text, id_text, id_value, text};
use fs_types::ObjectId;

use super::layer;
use super::tables::CONDITION;
use crate::condition::builds;

/// Replace the condition of a question; `None` leaves it without one.
pub(crate) async fn put_condition(
    c: &Conn<'_>,
    question: ObjectId,
    spec: Option<&ConditionSpec>,
) -> Result<(), Refusal> {
    let sql = "DELETE FROM survey_condition WHERE owner = ?";
    c.exec(sql, vec![id_value(question)]).await.map_err(layer)?;
    let Some(spec) = spec else { return Ok(()) };
    for pair in spec.to_args("")? {
        let row = vec![id_value(question), text(&pair.path), text(&pair.text)];
        c.insert(&CONDITION, row).await.map_err(layer)?;
    }
    Ok(())
}

/// The conditions of a survey by question id. Rows that say no description, or one the makers do not build (a `not`
/// that lost its part), are damage, never "no condition".
pub(crate) async fn conditions(
    c: &Conn<'_>,
    survey: ObjectId,
) -> Result<BTreeMap<String, ConditionSpec>, Refusal> {
    let sql = "SELECT c.owner, c.path, c.text FROM survey_condition c \
               JOIN survey_question q ON q.id = c.owner WHERE q.survey = ?";
    let rows = c.query(sql, vec![id_value(survey)]).await.map_err(layer)?;
    let mut pairs: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for r in &rows {
        let owner = id_text(get_id(r, 0).map_err(layer)?);
        let path = get_text(r, 1).map_err(layer)?;
        let value = get_text(r, 2).map_err(layer)?;
        pairs
            .entry(owner)
            .or_default()
            .push(Value::new(&path, &value));
    }
    let damaged = || Refusal::from_wire("unavailable", 503, "store-damaged", None);
    pairs
        .into_iter()
        .map(|(owner, pairs)| {
            let spec = ConditionSpec::from_args("", &pairs).map_err(|_| damaged())?;
            let spec = spec.ok_or_else(damaged)?;
            builds(&spec).map_err(|_| damaged())?;
            Ok((owner, spec))
        })
        .collect()
}
