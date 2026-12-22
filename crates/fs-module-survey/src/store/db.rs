//! The database handle.
//!
//! Pattern: Facade over the layer's store.

use fs_interfaces::module::Refusal;
use fs_objects::v5;

use super::{DOMAIN, layer};

/// How the store file was opened.
///
/// Pattern: Value object (a meaningful answer instead of a bare flag).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encryption {
    /// Pages and log are plain.
    None,
    /// Pages and log are encrypted by a key.
    Key,
}

/// The survey database (one file, one program: the module `survey`).
pub struct Store(v5::Store, Encryption);

impl Store {
    /// Open or create the database at `path`.
    ///
    /// # Errors
    /// `unavailable` when the engine or a step fails.
    pub async fn open(path: &str, now: i64) -> Result<Self, Refusal> {
        let inner = v5::Store::open(path, now).await.map_err(layer)?;
        inner.register_domain(&DOMAIN, now).await.map_err(layer)?;
        Ok(Self(inner, Encryption::None))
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
        Ok(Self(inner, Encryption::Key))
    }

    /// How the file was opened; sensitive categories are refused unless it is [`Encryption::Key`].
    #[must_use]
    pub fn encryption(&self) -> Encryption {
        self.1
    }

    /// The layer's store.
    #[must_use]
    pub fn layer(&self) -> &v5::Store {
        &self.0
    }
}
