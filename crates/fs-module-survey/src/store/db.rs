//! The database handle.
//!
//! Pattern: Facade over the layer's store.

use fs_interfaces::module::Refusal;
use fs_objects::v5;

use super::{DOMAIN, layer};

/// The survey database (one file, one program: the module `survey`).
pub struct Store(v5::Store, bool);

impl Store {
    /// Open or create the database at `path`.
    ///
    /// # Errors
    /// `unavailable` when the engine or a step fails.
    pub async fn open(path: &str, now: i64) -> Result<Self, Refusal> {
        let inner = v5::Store::open(path, now).await.map_err(layer)?;
        inner.register_domain(&DOMAIN, now).await.map_err(layer)?;
        Ok(Self(inner, false))
    }

    /// Open or create the database at `path` with pages and log encrypted by the key `keys` gives for `store_name`.
    ///
    /// # Errors
    /// `unavailable` when the key cannot be had or is wrong for the file, or the engine or a step fails.
    pub async fn open_encrypted(
        path: &str,
        now: i64,
        keys: &dyn fs_objects::KeyProvider,
        store_name: &str,
    ) -> Result<Self, Refusal> {
        let inner = v5::Store::open_encrypted(path, now, keys, store_name)
            .await
            .map_err(layer)?;
        inner.register_domain(&DOMAIN, now).await.map_err(layer)?;
        Ok(Self(inner, true))
    }

    /// Whether the file is encrypted (opened with a key); sensitive categories are refused when it is not.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.1
    }

    /// The layer's store.
    #[must_use]
    pub fn layer(&self) -> &v5::Store {
        &self.0
    }
}
