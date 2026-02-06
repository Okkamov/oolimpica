//! Database error types.

/// Errors from database operations.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    /// The requested record was not found.
    #[error("record not found: {0}")]
    NotFound(String),

    /// A uniqueness constraint was violated.
    #[error("unique constraint violation: {0}")]
    UniqueViolation(String),

    /// A foreign key constraint was violated.
    #[error("foreign key violation: {0}")]
    ForeignKeyViolation(String),

    /// An integrity constraint was violated (e.g., cycle in hierarchy).
    #[error("check constraint violation: {0}")]
    CheckViolation(String),

    /// A query failed for an unexpected reason.
    #[error("query error: {0}")]
    Query(String),

    /// A connection or pool error.
    #[error("connection error: {0}")]
    Connection(String),

    /// Migration error.
    #[error("migration error: {0}")]
    Migration(String),
}

impl From<sqlx::Error> for DbError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => DbError::NotFound("row not found".into()),
            sqlx::Error::Database(db_err) => {
                let code = db_err.code().unwrap_or_default();
                match code.as_ref() {
                    "23505" => DbError::UniqueViolation(db_err.message().to_string()),
                    "23503" => DbError::ForeignKeyViolation(db_err.message().to_string()),
                    "23514" => DbError::CheckViolation(db_err.message().to_string()),
                    _ => DbError::Query(db_err.message().to_string()),
                }
            }
            _ => DbError::Connection(err.to_string()),
        }
    }
}
