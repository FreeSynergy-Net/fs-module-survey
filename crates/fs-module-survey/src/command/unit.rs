//! One command is one transaction.
//!
//! Pattern: Template Method as a wrapper – begin, run the script, commit on `Ok`, roll back on a refusal.

use fs_interfaces::module::{Applied, Refusal};
use fs_interfaces::object::{Handler, Keyed, Reply, Stamped};
use fs_objects::v5::codec::id_text;
use fs_objects::v5::{Conn, Error};
use fs_types::ObjectId;

use crate::store::{Store, layer};

/// Pattern: Command – the body of ONE command inside its unit of work; the answer is the record it is about.
pub(super) trait Script: Send + Sync + 'static {
    const KEY: &'static str;
    async fn run(&self, c: &Conn<'_>, sent: &Stamped) -> Result<ObjectId, Refusal>;

    /// A refusal that depends on how the store itself was opened (before any work); by default none.
    ///
    /// # Errors
    /// A refusal the command owes for this store.
    fn admits_store(&self, _store: &Store, _sent: &Stamped) -> Result<(), Refusal> {
        Ok(())
    }
}

pub(super) struct Of<S>(S);

impl<S: Script> Of<S> {
    pub(super) fn boxed(script: S) -> Box<dyn Handler<Store>> {
        Box::new(Self(script))
    }
}

impl<S: Script> Keyed for Of<S> {
    fn key(&self) -> &'static str {
        S::KEY
    }
}

impl<S: Script> Handler<Store> for Of<S> {
    fn run<'a>(&'a self, store: &'a Store, sent: &'a Stamped) -> Reply<'a, Applied> {
        Box::pin(async move {
            self.0.admits_store(store, sent)?;
            let c = store.layer().begin().await.map_err(layer)?;
            match self.0.run(&c, sent).await {
                Ok(id) => {
                    c.finish(Ok(())).await.map_err(layer)?;
                    let mut done = Applied::default();
                    done.record = format!("urn:uuid:{}", id_text(id));
                    S::KEY.clone_into(&mut done.text);
                    Ok(done)
                }
                Err(refused) => {
                    // The error only makes the layer roll back; the refusal is what the caller gets.
                    let undo = Error::Unavailable(String::new());
                    let _ = c.finish::<()>(Err(undo)).await;
                    Err(refused)
                }
            }
        })
    }
}
