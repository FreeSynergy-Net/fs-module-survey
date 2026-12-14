//! Who made which survey and which question, as the envelopes say it (SECURITY).
//!
//! Pattern: Cache behind the port `Creators`: the rules are asked without waiting, the database answers only with waiting.
//! The envelope stays the source: the ledger is filled from it at the start and asks it again after every command. A record
//! it does not know has no creator, so nobody may anything on it (the closed side). A question has the creator of its survey.

use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

use fs_interfaces::module::Refusal;
use fs_objects::v5::codec::{get_id, get_text, id_text};

use super::{Store, layer};
use crate::rules::Creators;

/// The creators of the records of one store.
#[derive(Debug, Default)]
pub struct Ledger(RwLock<BTreeMap<String, String>>);

/// `(record, creator)` of every survey and every question, the trash included.
async fn envelopes(store: &Store) -> Result<BTreeMap<String, String>, Refusal> {
    let c = store.layer().begin().await.map_err(layer)?;
    let surveys =
        "SELECT s.id, o.attributed_to_id FROM survey_survey s JOIN objects o ON o.id = s.id";
    let questions =
        "SELECT q.id, o.attributed_to_id FROM survey_question q JOIN objects o ON o.id = q.survey";
    let (a, b) = (
        c.query(surveys, vec![]).await,
        c.query(questions, vec![]).await,
    );
    c.finish(Ok(())).await.map_err(layer)?;
    let (a, b) = (a.map_err(layer)?, b.map_err(layer)?);
    a.iter()
        .chain(&b)
        .map(|r| {
            let id = id_text(get_id(r, 0).map_err(layer)?);
            Ok((format!("urn:uuid:{id}"), get_text(r, 1).map_err(layer)?))
        })
        .collect()
}

impl Ledger {
    /// Read the envelopes of `store` again; what is gone from there is forgotten here.
    ///
    /// # Errors
    /// The store is unavailable; the ledger then keeps what it knew.
    pub async fn read(&self, store: &Store) -> Result<(), Refusal> {
        let now = envelopes(store).await?;
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = now;
        Ok(())
    }
}

impl Creators for Ledger {
    fn creator_of(&self, record: &str) -> Option<String> {
        let all = self.0.read().unwrap_or_else(PoisonError::into_inner);
        all.get(record).cloned()
    }
}
