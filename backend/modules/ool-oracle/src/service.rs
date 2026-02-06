//! Oracle service — business logic for oracle registration and message ingestion.

use chrono::Utc;
use ool_db::OracleRepository;
use ool_domain::oracle::{NewOracleMessage, OracleId, OracleMessage, OracleRegistration};
use ool_domain::activity::ActivityId;
use ool_domain::user::UserId;
use uuid::Uuid;

use crate::error::OracleError;
use crate::validation::validate_message_against_schema;

/// Service layer for oracle operations.
///
/// Generic over `R` so the underlying storage can be swapped in tests
/// (e.g., an in-memory mock) or production (e.g., PostgreSQL).
pub struct OracleService<R: OracleRepository> {
    repo: R,
}

impl<R: OracleRepository> OracleService<R> {
    /// Create a new `OracleService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Register a new oracle for an activity.
    ///
    /// Returns [`OracleError::AlreadyRegistered`] if the user already has an
    /// oracle registered for the given activity.
    pub async fn register(
        &self,
        user_id: UserId,
        activity_id: ActivityId,
        name: String,
        message_schema: serde_json::Value,
    ) -> Result<OracleRegistration, OracleError> {
        // Check for existing registration.
        let existing = self
            .repo
            .find_oracle_for_activity(user_id, activity_id)
            .await?;

        if existing.is_some() {
            return Err(OracleError::AlreadyRegistered(format!(
                "user {user_id} already has an oracle for activity {activity_id}"
            )));
        }

        let registration = OracleRegistration {
            id: OracleId::new(),
            user_id,
            activity_id,
            name,
            message_schema,
            is_active: true,
            created_at: Utc::now(),
        };

        let saved = self.repo.register_oracle(&registration).await?;
        Ok(saved)
    }

    /// Submit a new message to an oracle.
    ///
    /// Validates the message data against the oracle's schema before persisting.
    ///
    /// # Errors
    ///
    /// - [`OracleError::NotFound`] if the oracle does not exist.
    /// - [`OracleError::NotActive`] if the oracle is deactivated.
    /// - [`OracleError::SchemaValidationFailed`] if the message data does not
    ///   conform to the oracle's schema.
    pub async fn submit_message(
        &self,
        oracle_id: OracleId,
        new_message: NewOracleMessage,
    ) -> Result<OracleMessage, OracleError> {
        let oracle = self
            .repo
            .find_oracle_by_id(oracle_id)
            .await?
            .ok_or_else(|| OracleError::NotFound(format!("oracle {oracle_id}")))?;

        if !oracle.is_active {
            return Err(OracleError::NotActive(format!("oracle {oracle_id}")));
        }

        validate_message_against_schema(&new_message.data, &oracle.message_schema)?;

        let message = OracleMessage {
            id: Uuid::now_v7(),
            oracle_id: oracle.id,
            activity_id: oracle.activity_id,
            schema_version: new_message.schema_version,
            message_type: new_message.message_type,
            timestamp: Utc::now(),
            data: new_message.data,
        };

        self.repo.store_message(&message).await?;
        Ok(message)
    }

    /// Retrieve an oracle by its ID.
    ///
    /// Returns `None` inside `Ok` if no oracle with the given ID exists.
    pub async fn get_oracle(
        &self,
        oracle_id: OracleId,
    ) -> Result<Option<OracleRegistration>, OracleError> {
        let oracle = self.repo.find_oracle_by_id(oracle_id).await?;
        Ok(oracle)
    }

    /// Deactivate an oracle, preventing it from accepting further messages.
    ///
    /// # Errors
    ///
    /// Returns [`OracleError::NotFound`] if no oracle with the given ID exists.
    pub async fn deactivate(
        &self,
        oracle_id: OracleId,
    ) -> Result<OracleRegistration, OracleError> {
        let mut oracle = self
            .repo
            .find_oracle_by_id(oracle_id)
            .await?
            .ok_or_else(|| OracleError::NotFound(format!("oracle {oracle_id}")))?;

        oracle.is_active = false;

        let updated = self.repo.register_oracle(&oracle).await?;
        Ok(updated)
    }
}
