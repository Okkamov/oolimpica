//! Group service — business logic for hierarchical group management.

use ool_db::GroupRepository;
use ool_domain::{Group, GroupChildType, GroupId, NewGroup, UserId, GROUP_DEPTH_SOFT_CAP};
use uuid::Uuid;

use crate::error::SocialError;

/// Service that orchestrates group hierarchy operations on top of a
/// [`GroupRepository`] implementation.
pub struct GroupService<R: GroupRepository> {
    repo: R,
}

impl<R: GroupRepository> GroupService<R> {
    /// Create a new `GroupService` wrapping the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new group owned by `owner_id`.
    pub async fn create(
        &self,
        owner_id: UserId,
        new: &NewGroup,
    ) -> Result<Group, SocialError> {
        let group = self.repo.create_group(owner_id, new).await?;
        Ok(group)
    }

    /// Look up a group by its ID.
    ///
    /// Returns `Err(SocialError::GroupNotFound)` if the group does not exist.
    pub async fn get(&self, group_id: GroupId) -> Result<Group, SocialError> {
        self.repo
            .find_by_id(group_id)
            .await?
            .ok_or(SocialError::GroupNotFound)
    }

    /// Add a child entity to a parent group.
    ///
    /// Performs two validations before adding:
    /// 1. **Cycle check** — rejects if `child_id` is an ancestor of `parent_id`.
    /// 2. **Depth check** — rejects if the resulting depth would exceed
    ///    [`GROUP_DEPTH_SOFT_CAP`].
    pub async fn add_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
        child_type: GroupChildType,
    ) -> Result<(), SocialError> {
        // 1. Cycle detection — check_cycle returns true when a cycle would form.
        let has_cycle = self.repo.check_cycle(parent_id, child_id).await?;
        if has_cycle {
            return Err(SocialError::CycleDetected);
        }

        // 2. Depth validation — ancestors of the parent determine the new depth.
        let ancestors = self.repo.get_ancestors(parent_id.0).await?;
        let new_depth = ancestors.len() as u16 + 1;
        if new_depth > GROUP_DEPTH_SOFT_CAP {
            return Err(SocialError::DepthExceeded {
                max: GROUP_DEPTH_SOFT_CAP,
            });
        }

        self.repo.add_child(parent_id, child_id, child_type).await?;
        Ok(())
    }

    /// Remove a child entity from a parent group.
    pub async fn remove_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
    ) -> Result<(), SocialError> {
        self.repo.remove_child(parent_id, child_id).await?;
        Ok(())
    }

    /// Get all ancestor groups of the given entity.
    pub async fn get_ancestors(
        &self,
        entity_id: Uuid,
    ) -> Result<Vec<GroupId>, SocialError> {
        let ancestors = self.repo.get_ancestors(entity_id).await?;
        Ok(ancestors)
    }

    /// Get all descendant entities of the given group.
    pub async fn get_descendants(
        &self,
        group_id: GroupId,
    ) -> Result<Vec<Uuid>, SocialError> {
        let descendants = self.repo.get_descendants(group_id).await?;
        Ok(descendants)
    }
}
