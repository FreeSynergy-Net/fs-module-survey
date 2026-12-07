//! The database handle.
//!
//! Pattern: Facade over the layer's store.

use fs_interfaces::module::Refusal;
use fs_objects::v5;

use super::{DOMAIN, layer};

/// The survey database (one file, one program: the module `survey`).
pub struct Store(v5::Store);

impl Store {
    /// Open or create the database at `path`.
    ///
    /// # Errors
    /// `unavailable` when the engine or a step fails.
    pub async fn open(path: &str, now: i64) -> Result<Self, Refusal> {
        let inner = v5::Store::open(path, now).await.map_err(layer)?;
        inner.register_domain(&DOMAIN, now).await.map_err(layer)?;
        Ok(Self(inner))
    }

    /// The layer's store.
    #[must_use]
    pub fn layer(&self) -> &v5::Store {
        &self.0
    }
}
