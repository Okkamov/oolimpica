//! Community service — business logic for community management and membership.

use ool_db::CommunityRepository;
use ool_domain::{Community, CommunityId, NewCommunity, UserId};

use crate::error::SocialError;

/// Service that orchestrates community operations on top of a
/// [`CommunityRepository`] implementation.
pub struct CommunityService<R: CommunityRepository> {
    repo: R,
}

impl<R: CommunityRepository> CommunityService<R> {
    /// Create a new `CommunityService` wrapping the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new community owned by `owner_id`.
    pub async fn create(
        &self,
        owner_id: UserId,
        new: &NewCommunity,
    ) -> Result<Community, SocialError> {
        let community = self.repo.create_community(owner_id, new).await?;
        Ok(community)
    }

    /// Look up a community by its ID.
    ///
    /// Returns `Err(SocialError::CommunityNotFound)` if the community does not exist.
    pub async fn get(&self, community_id: CommunityId) -> Result<Community, SocialError> {
        self.repo
            .find_by_id(community_id)
            .await?
            .ok_or(SocialError::CommunityNotFound)
    }

    /// Add a user as a member of the community.
    pub async fn add_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), SocialError> {
        // Verify community exists.
        let _community = self.get(community_id).await?;
        self.repo.add_member(community_id, user_id).await?;
        Ok(())
    }

    /// Remove a user from the community.
    pub async fn remove_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), SocialError> {
        // Verify community exists.
        let _community = self.get(community_id).await?;
        self.repo.remove_member(community_id, user_id).await?;
        Ok(())
    }
}
