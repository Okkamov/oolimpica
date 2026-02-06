//! Database connection pool wrapper.

use sqlx::PgPool;

/// Wrapper around `sqlx::PgPool` providing connection pooling and
/// convenience methods.
#[derive(Debug, Clone)]
pub struct DbPool {
    inner: PgPool,
}

impl DbPool {
    /// Create a new pool from an existing `PgPool`.
    pub fn new(pool: PgPool) -> Self {
        Self { inner: pool }
    }

    /// Connect to the database using the given URL.
    ///
    /// # Errors
    ///
    /// Returns an error if the connection cannot be established.
    pub async fn connect(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPool::connect(database_url).await?;
        Ok(Self { inner: pool })
    }

    /// Get a reference to the inner `PgPool`.
    pub fn inner(&self) -> &PgPool {
        &self.inner
    }

    /// Consume the wrapper and return the inner `PgPool`.
    pub fn into_inner(self) -> PgPool {
        self.inner
    }
}

impl std::ops::Deref for DbPool {
    type Target = PgPool;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl From<PgPool> for DbPool {
    fn from(pool: PgPool) -> Self {
        Self { inner: pool }
    }
}
