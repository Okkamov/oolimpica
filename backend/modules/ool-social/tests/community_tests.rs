//! Integration tests for community CRUD and membership operations.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use ool_db::{CommunityRepository, DbError};
use ool_domain::{Community, CommunityId, NewCommunity, UserId};
use ool_social::error::SocialError;
use ool_social::CommunityService;

use chrono::Utc;

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory mock implementation of [`CommunityRepository`].
struct MockCommunityRepo {
    communities: Arc<Mutex<HashMap<CommunityId, Community>>>,
    members: Arc<Mutex<HashMap<CommunityId, HashSet<UserId>>>>,
}

impl MockCommunityRepo {
    fn new() -> Self {
        Self {
            communities: Arc::new(Mutex::new(HashMap::new())),
            members: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl CommunityRepository for MockCommunityRepo {
    async fn create_community(
        &self,
        owner_id: UserId,
        new: &NewCommunity,
    ) -> Result<Community, DbError> {
        let now = Utc::now();
        let community = Community {
            id: CommunityId::new(),
            name: new.name.clone(),
            description: new.description.clone(),
            owner_id,
            avatar_url: None,
            member_count: 0,
            created_at: now,
            updated_at: now,
        };
        self.communities
            .lock()
            .unwrap()
            .insert(community.id, community.clone());
        Ok(community)
    }

    async fn find_by_id(&self, id: CommunityId) -> Result<Option<Community>, DbError> {
        Ok(self.communities.lock().unwrap().get(&id).cloned())
    }

    async fn add_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), DbError> {
        let mut members = self.members.lock().unwrap();
        let set = members.entry(community_id).or_default();
        if !set.insert(user_id) {
            return Err(DbError::UniqueViolation(
                "user is already a member".into(),
            ));
        }
        // Bump member count.
        if let Some(c) = self.communities.lock().unwrap().get_mut(&community_id) {
            c.member_count += 1;
        }
        Ok(())
    }

    async fn remove_member(
        &self,
        community_id: CommunityId,
        user_id: UserId,
    ) -> Result<(), DbError> {
        let mut members = self.members.lock().unwrap();
        let set = members.entry(community_id).or_default();
        if !set.remove(&user_id) {
            return Err(DbError::NotFound("user is not a member".into()));
        }
        if let Some(c) = self.communities.lock().unwrap().get_mut(&community_id) {
            c.member_count = c.member_count.saturating_sub(1);
        }
        Ok(())
    }
}

// ── Helper ──────────────────────────────────────────────────────────────

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_create_community() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let new = NewCommunity {
            name: "Runners".into(),
            description: Some("A running club".into()),
        };

        let community = svc.create(owner, &new).await.unwrap();
        assert_eq!(community.name, "Runners");
        assert_eq!(community.description.as_deref(), Some("A running club"));
        assert_eq!(community.owner_id, owner);
        assert_eq!(community.member_count, 0);
    });
}

#[test]
fn test_get_existing_community() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let created = svc
            .create(
                owner,
                &NewCommunity {
                    name: "Cyclists".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let fetched = svc.get(created.id).await.unwrap();
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.name, "Cyclists");
    });
}

#[test]
fn test_get_nonexistent_community_returns_not_found() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let result = svc.get(CommunityId::new()).await;
        assert!(matches!(result, Err(SocialError::CommunityNotFound)));
    });
}

#[test]
fn test_add_member() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let community = svc
            .create(
                owner,
                &NewCommunity {
                    name: "Swimmers".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let member = UserId::new();
        svc.add_member(community.id, member).await.unwrap();

        // Verify member count increased.
        let updated = svc.get(community.id).await.unwrap();
        assert_eq!(updated.member_count, 1);
    });
}

#[test]
fn test_add_duplicate_member_fails() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let community = svc
            .create(
                owner,
                &NewCommunity {
                    name: "Climbers".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let member = UserId::new();
        svc.add_member(community.id, member).await.unwrap();

        // Adding the same member again should fail.
        let result = svc.add_member(community.id, member).await;
        assert!(result.is_err(), "duplicate add_member should fail");
    });
}

#[test]
fn test_remove_member() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let community = svc
            .create(
                owner,
                &NewCommunity {
                    name: "Hikers".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let member = UserId::new();
        svc.add_member(community.id, member).await.unwrap();
        svc.remove_member(community.id, member).await.unwrap();

        let updated = svc.get(community.id).await.unwrap();
        assert_eq!(updated.member_count, 0);
    });
}

#[test]
fn test_remove_nonexistent_member_fails() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let owner = UserId::new();
        let community = svc
            .create(
                owner,
                &NewCommunity {
                    name: "Kayakers".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let stranger = UserId::new();
        let result = svc.remove_member(community.id, stranger).await;
        assert!(result.is_err(), "removing a non-member should fail");
    });
}

#[test]
fn test_add_member_to_nonexistent_community_fails() {
    rt().block_on(async {
        let svc = CommunityService::new(MockCommunityRepo::new());
        let result = svc.add_member(CommunityId::new(), UserId::new()).await;
        assert!(matches!(result, Err(SocialError::CommunityNotFound)));
    });
}
