//! Integration tests for group creation, hierarchy, and cycle detection.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use ool_db::{DbError, GroupRepository};
use ool_domain::{Group, GroupChildType, GroupId, NewGroup, UserId, GROUP_DEPTH_SOFT_CAP};
use ool_social::error::SocialError;
use ool_social::GroupService;

use chrono::Utc;
use uuid::Uuid;

// ── Mock Repository ─────────────────────────────────────────────────────

/// An edge in the mock group hierarchy.
#[derive(Clone, Debug)]
struct MockEdge {
    child_id: Uuid,
    #[allow(dead_code)]
    child_type: GroupChildType,
}

/// In-memory mock implementation of [`GroupRepository`].
struct MockGroupRepo {
    groups: Arc<Mutex<HashMap<GroupId, Group>>>,
    /// parent_id -> set of children.
    edges: Arc<Mutex<HashMap<GroupId, Vec<MockEdge>>>>,
}

impl MockGroupRepo {
    fn new() -> Self {
        Self {
            groups: Arc::new(Mutex::new(HashMap::new())),
            edges: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

impl GroupRepository for MockGroupRepo {
    async fn create_group(
        &self,
        owner_id: UserId,
        new: &NewGroup,
    ) -> Result<Group, DbError> {
        let now = Utc::now();
        let group = Group {
            id: GroupId::new(),
            name: new.name.clone(),
            description: new.description.clone(),
            owner_id,
            avatar_url: None,
            created_at: now,
            updated_at: now,
        };
        self.groups
            .lock()
            .unwrap()
            .insert(group.id, group.clone());
        Ok(group)
    }

    async fn find_by_id(&self, id: GroupId) -> Result<Option<Group>, DbError> {
        Ok(self.groups.lock().unwrap().get(&id).cloned())
    }

    async fn add_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
        child_type: GroupChildType,
    ) -> Result<(), DbError> {
        let mut edges = self.edges.lock().unwrap();
        edges
            .entry(parent_id)
            .or_default()
            .push(MockEdge { child_id, child_type });
        Ok(())
    }

    async fn remove_child(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
    ) -> Result<(), DbError> {
        let mut edges = self.edges.lock().unwrap();
        if let Some(children) = edges.get_mut(&parent_id) {
            children.retain(|e| e.child_id != child_id);
        }
        Ok(())
    }

    async fn get_ancestors(&self, id: Uuid) -> Result<Vec<GroupId>, DbError> {
        let edges = self.edges.lock().unwrap();
        let mut ancestors = Vec::new();
        let mut visited = HashSet::new();
        let mut queue = vec![id];

        while let Some(current) = queue.pop() {
            for (parent_id, children) in edges.iter() {
                if children.iter().any(|e| e.child_id == current) && visited.insert(*parent_id) {
                    ancestors.push(*parent_id);
                    queue.push(parent_id.0);
                }
            }
        }
        Ok(ancestors)
    }

    async fn get_descendants(&self, id: GroupId) -> Result<Vec<Uuid>, DbError> {
        let edges = self.edges.lock().unwrap();
        let mut descendants = Vec::new();
        let mut visited = HashSet::new();
        let mut queue = vec![id.0];

        while let Some(current) = queue.pop() {
            let current_gid = GroupId(current);
            if let Some(children) = edges.get(&current_gid) {
                for edge in children {
                    if visited.insert(edge.child_id) {
                        descendants.push(edge.child_id);
                        queue.push(edge.child_id);
                    }
                }
            }
        }
        Ok(descendants)
    }

    async fn check_cycle(
        &self,
        parent_id: GroupId,
        child_id: Uuid,
    ) -> Result<bool, DbError> {
        // A cycle would form if child_id is an ancestor of parent_id,
        // or if child_id == parent_id.
        if child_id == parent_id.0 {
            return Ok(true);
        }
        let ancestors = self.get_ancestors(parent_id.0).await?;
        Ok(ancestors.iter().any(|a| a.0 == child_id))
    }
}

// ── Helper ──────────────────────────────────────────────────────────────

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_create_group() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();
        let new = NewGroup {
            name: "League A".into(),
            description: Some("Top-tier league".into()),
        };

        let group = svc.create(owner, &new).await.unwrap();
        assert_eq!(group.name, "League A");
        assert_eq!(group.description.as_deref(), Some("Top-tier league"));
        assert_eq!(group.owner_id, owner);
    });
}

#[test]
fn test_get_existing_group() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();
        let created = svc
            .create(
                owner,
                &NewGroup {
                    name: "Division B".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let fetched = svc.get(created.id).await.unwrap();
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.name, "Division B");
    });
}

#[test]
fn test_get_nonexistent_group_returns_not_found() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let result = svc.get(GroupId::new()).await;
        assert!(matches!(result, Err(SocialError::GroupNotFound)));
    });
}

#[test]
fn test_add_child_and_get_descendants() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        let parent = svc
            .create(
                owner,
                &NewGroup {
                    name: "Parent".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let child_id = Uuid::now_v7();
        svc.add_child(parent.id, child_id, GroupChildType::Individual)
            .await
            .unwrap();

        let descendants = svc.get_descendants(parent.id).await.unwrap();
        assert_eq!(descendants.len(), 1);
        assert_eq!(descendants[0], child_id);
    });
}

#[test]
fn test_remove_child() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        let parent = svc
            .create(
                owner,
                &NewGroup {
                    name: "Parent".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let child_id = Uuid::now_v7();
        svc.add_child(parent.id, child_id, GroupChildType::Community)
            .await
            .unwrap();

        svc.remove_child(parent.id, child_id).await.unwrap();

        let descendants = svc.get_descendants(parent.id).await.unwrap();
        assert!(descendants.is_empty());
    });
}

#[test]
fn test_get_ancestors() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        let grandparent = svc
            .create(
                owner,
                &NewGroup {
                    name: "Grandparent".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        let parent = svc
            .create(
                owner,
                &NewGroup {
                    name: "Parent".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        // grandparent -> parent (as Group child)
        svc.add_child(grandparent.id, parent.id.0, GroupChildType::Group)
            .await
            .unwrap();

        let child_id = Uuid::now_v7();
        // parent -> child (as Individual)
        svc.add_child(parent.id, child_id, GroupChildType::Individual)
            .await
            .unwrap();

        let ancestors = svc.get_ancestors(child_id).await.unwrap();
        assert_eq!(ancestors.len(), 2);
        assert!(ancestors.contains(&parent.id));
        assert!(ancestors.contains(&grandparent.id));
    });
}

#[test]
fn test_cycle_detection_self_reference() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        let group = svc
            .create(
                owner,
                &NewGroup {
                    name: "Self-loop".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        // A group cannot be its own child.
        let result = svc
            .add_child(group.id, group.id.0, GroupChildType::Group)
            .await;
        assert!(
            matches!(result, Err(SocialError::CycleDetected)),
            "self-reference should be detected as a cycle"
        );
    });
}

#[test]
fn test_cycle_detection_indirect() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        let a = svc
            .create(
                owner,
                &NewGroup {
                    name: "A".into(),
                    description: None,
                },
            )
            .await
            .unwrap();
        let b = svc
            .create(
                owner,
                &NewGroup {
                    name: "B".into(),
                    description: None,
                },
            )
            .await
            .unwrap();
        let c = svc
            .create(
                owner,
                &NewGroup {
                    name: "C".into(),
                    description: None,
                },
            )
            .await
            .unwrap();

        // A -> B -> C
        svc.add_child(a.id, b.id.0, GroupChildType::Group)
            .await
            .unwrap();
        svc.add_child(b.id, c.id.0, GroupChildType::Group)
            .await
            .unwrap();

        // C -> A would create a cycle.
        let result = svc
            .add_child(c.id, a.id.0, GroupChildType::Group)
            .await;
        assert!(
            matches!(result, Err(SocialError::CycleDetected)),
            "indirect cycle should be detected"
        );
    });
}

#[test]
fn test_depth_exceeded() {
    rt().block_on(async {
        let svc = GroupService::new(MockGroupRepo::new());
        let owner = UserId::new();

        // Build a chain of GROUP_DEPTH_SOFT_CAP + 1 groups to exceed the limit.
        let mut groups = Vec::new();
        for i in 0..=(GROUP_DEPTH_SOFT_CAP as usize) {
            let g = svc
                .create(
                    owner,
                    &NewGroup {
                        name: format!("Level-{i}"),
                        description: None,
                    },
                )
                .await
                .unwrap();
            groups.push(g);
        }

        // Chain them: groups[0] -> groups[1] -> ... -> groups[SOFT_CAP]
        for i in 0..(groups.len() - 1) {
            let parent_id = groups[i].id;
            let child_id = groups[i + 1].id.0;
            let result = svc
                .add_child(parent_id, child_id, GroupChildType::Group)
                .await;

            if i < GROUP_DEPTH_SOFT_CAP as usize {
                assert!(
                    result.is_ok(),
                    "depth {depth} should be allowed (cap is {cap})",
                    depth = i + 1,
                    cap = GROUP_DEPTH_SOFT_CAP,
                );
            } else {
                assert!(
                    matches!(result, Err(SocialError::DepthExceeded { .. })),
                    "depth {depth} should exceed soft cap {cap}",
                    depth = i + 1,
                    cap = GROUP_DEPTH_SOFT_CAP,
                );
            }
        }
    });
}
