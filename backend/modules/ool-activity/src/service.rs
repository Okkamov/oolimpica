//! Activity business logic: definition CRUD, lifecycle state machine, and instance management.

use ool_db::{ActivityFilter, ActivityRepository};
use ool_domain::activity::{
    ActivityDefinition, ActivityDefinitionState, ActivityId, ActivityInstance, ActivityInstanceId,
    ActivityState, NewActivityDefinition,
};
use ool_domain::user::UserId;

use crate::error::ActivityError;

/// Core service for managing activity definitions and instances.
///
/// Generic over the repository implementation, enabling test doubles
/// and alternative storage backends.
pub struct ActivityService<R: ActivityRepository> {
    repo: R,
}

impl<R: ActivityRepository> ActivityService<R> {
    /// Create a new `ActivityService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new activity definition in `Draft` state.
    ///
    /// The definition is persisted immediately; the caller becomes its author.
    pub async fn create_definition(
        &self,
        author_id: UserId,
        new_def: &NewActivityDefinition,
    ) -> Result<ActivityDefinition, ActivityError> {
        let definition = self.repo.create_definition(author_id, new_def).await?;

        tracing::info!(
            activity_id = %definition.id,
            author_id = %author_id,
            name = %definition.name,
            "activity definition created"
        );

        Ok(definition)
    }

    /// Publish a draft definition, making it available for instance creation.
    ///
    /// Transitions `Draft -> Published`. Returns an error if the definition
    /// is not in `Draft` state.
    pub async fn publish_definition(
        &self,
        activity_id: ActivityId,
    ) -> Result<ActivityDefinition, ActivityError> {
        let definition = self
            .repo
            .find_definition_by_id(activity_id)
            .await?
            .ok_or_else(|| ActivityError::DefinitionNotFound(activity_id.to_string()))?;

        if definition.state != ActivityDefinitionState::Draft {
            return Err(ActivityError::InvalidDefinitionState {
                expected: format!("{:?}", ActivityDefinitionState::Draft),
                actual: format!("{:?}", definition.state),
            });
        }

        self.repo
            .update_definition_state(activity_id, ActivityDefinitionState::Published)
            .await?;

        tracing::info!(activity_id = %activity_id, "activity definition published");

        self.get_definition(activity_id).await
    }

    /// Deprecate a published definition, preventing new instance creation.
    ///
    /// Transitions `Published -> Deprecated`. Returns an error if the definition
    /// is not in `Published` state.
    pub async fn deprecate_definition(
        &self,
        activity_id: ActivityId,
    ) -> Result<ActivityDefinition, ActivityError> {
        let definition = self
            .repo
            .find_definition_by_id(activity_id)
            .await?
            .ok_or_else(|| ActivityError::DefinitionNotFound(activity_id.to_string()))?;

        if definition.state != ActivityDefinitionState::Published {
            return Err(ActivityError::InvalidDefinitionState {
                expected: format!("{:?}", ActivityDefinitionState::Published),
                actual: format!("{:?}", definition.state),
            });
        }

        self.repo
            .update_definition_state(activity_id, ActivityDefinitionState::Deprecated)
            .await?;

        tracing::info!(activity_id = %activity_id, "activity definition deprecated");

        self.get_definition(activity_id).await
    }

    /// Retrieve a single activity definition by its ID.
    ///
    /// Returns `None` semantics as an `ActivityError::DefinitionNotFound`.
    pub async fn get_definition(
        &self,
        activity_id: ActivityId,
    ) -> Result<ActivityDefinition, ActivityError> {
        self.repo
            .find_definition_by_id(activity_id)
            .await?
            .ok_or_else(|| ActivityError::DefinitionNotFound(activity_id.to_string()))
    }

    /// Retrieve a single activity instance by its ID.
    pub async fn get_instance(
        &self,
        instance_id: ActivityInstanceId,
    ) -> Result<ActivityInstance, ActivityError> {
        self.repo
            .find_instance_by_id(instance_id)
            .await?
            .ok_or_else(|| ActivityError::InstanceNotFound(instance_id.to_string()))
    }

    /// List activity definitions matching the given filter.
    pub async fn list_definitions(
        &self,
        filter: &ActivityFilter,
    ) -> Result<Vec<ActivityDefinition>, ActivityError> {
        let definitions = self.repo.list_definitions(filter).await?;
        Ok(definitions)
    }

    /// Create a new activity instance from a **published** definition.
    ///
    /// The instance starts in `Draft` state. Returns an error if the
    /// definition is not in `Published` state.
    pub async fn create_instance(
        &self,
        definition_id: ActivityId,
    ) -> Result<ActivityInstance, ActivityError> {
        let definition = self
            .repo
            .find_definition_by_id(definition_id)
            .await?
            .ok_or_else(|| ActivityError::DefinitionNotFound(definition_id.to_string()))?;

        if definition.state != ActivityDefinitionState::Published {
            return Err(ActivityError::DefinitionNotPublished);
        }

        let instance = self.repo.create_instance(definition_id).await?;

        tracing::info!(
            instance_id = %instance.id,
            definition_id = %definition_id,
            "activity instance created"
        );

        Ok(instance)
    }

    /// Transition an activity instance to a new state.
    ///
    /// Validates the transition against the state machine defined in
    /// `ActivityState::can_transition_to`. The caller must supply the
    /// current state for optimistic concurrency validation.
    pub async fn transition_instance(
        &self,
        activity_id: ActivityId,
        instance_id: ActivityInstanceId,
        current_state: ActivityState,
        target_state: ActivityState,
    ) -> Result<ActivityInstance, ActivityError> {
        let instance = self
            .repo
            .find_instance_by_id(instance_id)
            .await?
            .ok_or_else(|| ActivityError::InstanceNotFound(instance_id.to_string()))?;

        if instance.definition_id != activity_id {
            return Err(ActivityError::InstanceNotFound(instance_id.to_string()));
        }

        if instance.state != current_state {
            return Err(ActivityError::InstanceStateMismatch {
                expected: format!("{current_state:?}"),
                actual: format!("{:?}", instance.state),
            });
        }

        let new_state = instance.state.transition(target_state).map_err(|_| {
            ActivityError::InvalidStateTransition {
                from: format!("{:?}", instance.state),
                to: format!("{target_state:?}"),
            }
        })?;

        self.repo
            .update_instance_state(instance_id, new_state)
            .await?;

        let updated = self
            .repo
            .find_instance_by_id(instance_id)
            .await?
            .ok_or_else(|| ActivityError::InstanceNotFound(instance_id.to_string()))?;

        tracing::info!(
            activity_id = %activity_id,
            instance_id = %instance_id,
            from = ?instance.state,
            to = ?new_state,
            "activity instance state transitioned"
        );

        Ok(updated)
    }
}
