//! Integration-style tests for [`ForumService`] using an in-memory mock repository.

use std::sync::{Arc, Mutex};

use chrono::Utc;
use ool_db::DbError;
use ool_domain::UserId;
use ool_forum::types::{ForumThread, NewPost, NewThread, Post, PostId, ThreadId};
use ool_forum::{ForumRepository, ForumService};
use uuid::Uuid;

// ── In-Memory Mock Repository ───────────────────────────────────────────

/// Shared mutable state for the mock repository.
#[derive(Debug, Default)]
struct MockState {
    threads: Vec<ForumThread>,
    posts: Vec<Post>,
}

/// A mock [`ForumRepository`] backed by `Arc<Mutex<MockState>>`.
#[derive(Debug, Clone)]
struct MockForumRepo {
    state: Arc<Mutex<MockState>>,
}

impl MockForumRepo {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MockState::default())),
        }
    }
}

impl ForumRepository for MockForumRepo {
    async fn create_thread(
        &self,
        author_id: UserId,
        new: &NewThread,
    ) -> Result<ForumThread, DbError> {
        let mut state = self.state.lock().unwrap();
        let now = Utc::now();
        let thread = ForumThread {
            id: ThreadId::new(),
            forum_entity_id: new.forum_entity_id,
            author_id,
            title: new.title.clone(),
            is_pinned: false,
            is_locked: false,
            post_count: 1,
            created_at: now,
            updated_at: now,
        };
        // Also create the first post.
        let first_post = Post {
            id: PostId::new(),
            thread_id: thread.id,
            author_id,
            body: new.body.clone(),
            parent_post_id: None,
            is_edited: false,
            created_at: now,
            updated_at: now,
        };
        state.threads.push(thread.clone());
        state.posts.push(first_post);
        Ok(thread)
    }

    async fn find_thread_by_id(&self, id: ThreadId) -> Result<Option<ForumThread>, DbError> {
        let state = self.state.lock().unwrap();
        Ok(state.threads.iter().find(|t| t.id == id).cloned())
    }

    async fn list_threads(
        &self,
        forum_entity_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ForumThread>, DbError> {
        let state = self.state.lock().unwrap();
        let threads: Vec<ForumThread> = state
            .threads
            .iter()
            .filter(|t| t.forum_entity_id == forum_entity_id)
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(threads)
    }

    async fn create_post(
        &self,
        thread_id: ThreadId,
        author_id: UserId,
        new: &NewPost,
    ) -> Result<Post, DbError> {
        let mut state = self.state.lock().unwrap();
        let now = Utc::now();
        let post = Post {
            id: PostId::new(),
            thread_id,
            author_id,
            body: new.body.clone(),
            parent_post_id: new.parent_post_id,
            is_edited: false,
            created_at: now,
            updated_at: now,
        };
        // Increment thread post count.
        if let Some(thread) = state.threads.iter_mut().find(|t| t.id == thread_id) {
            thread.post_count += 1;
            thread.updated_at = now;
        }
        state.posts.push(post.clone());
        Ok(post)
    }

    async fn list_posts(
        &self,
        thread_id: ThreadId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Post>, DbError> {
        let state = self.state.lock().unwrap();
        let posts: Vec<Post> = state
            .posts
            .iter()
            .filter(|p| p.thread_id == thread_id)
            .skip(offset as usize)
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(posts)
    }

    async fn lock_thread(&self, id: ThreadId) -> Result<(), DbError> {
        let mut state = self.state.lock().unwrap();
        if let Some(thread) = state.threads.iter_mut().find(|t| t.id == id) {
            thread.is_locked = true;
            thread.updated_at = Utc::now();
        }
        Ok(())
    }

    async fn pin_thread(&self, id: ThreadId) -> Result<(), DbError> {
        let mut state = self.state.lock().unwrap();
        if let Some(thread) = state.threads.iter_mut().find(|t| t.id == id) {
            thread.is_pinned = true;
            thread.updated_at = Utc::now();
        }
        Ok(())
    }
}

// ── Helper ──────────────────────────────────────────────────────────────

/// Convenience wrapper: run an async block on a fresh Tokio runtime.
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Runtime::new().unwrap().block_on(f)
}

fn make_service() -> ForumService<MockForumRepo> {
    ForumService::new(MockForumRepo::new())
}

fn sample_new_thread() -> NewThread {
    NewThread {
        forum_entity_id: Uuid::now_v7(),
        title: "Best practices for Rust async?".into(),
        body: "I'd like to discuss common patterns...".into(),
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_create_thread() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();

        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        assert_eq!(thread.title, new_thread.title);
        assert_eq!(thread.author_id, author);
        assert_eq!(thread.forum_entity_id, new_thread.forum_entity_id);
        assert!(!thread.is_pinned);
        assert!(!thread.is_locked);
        assert_eq!(thread.post_count, 1);
    });
}

#[test]
fn test_reply_to_thread() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();
        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        let replier = UserId::new();
        let reply = NewPost {
            body: "Great topic! Here's my take...".into(),
            parent_post_id: None,
        };

        let post = svc.reply(thread.id, replier, &reply).await.unwrap();

        assert_eq!(post.thread_id, thread.id);
        assert_eq!(post.author_id, replier);
        assert_eq!(post.body, reply.body);
        assert!(post.parent_post_id.is_none());
        assert!(!post.is_edited);
    });
}

#[test]
fn test_cannot_reply_to_locked_thread() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();
        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        // Lock the thread.
        svc.lock_thread(thread.id).await.unwrap();

        // Attempt to reply should fail.
        let reply = NewPost {
            body: "This should not go through.".into(),
            parent_post_id: None,
        };
        let err = svc
            .reply(thread.id, UserId::new(), &reply)
            .await
            .unwrap_err();

        assert!(
            matches!(err, ool_forum::ForumError::Locked(_)),
            "expected ForumError::Locked, got: {err:?}"
        );
    });
}

#[test]
fn test_pin_thread() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();
        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        assert!(!thread.is_pinned);

        svc.pin_thread(thread.id).await.unwrap();

        let pinned = svc.get_thread(thread.id).await.unwrap();
        assert!(pinned.is_pinned);
    });
}

#[test]
fn test_lock_thread() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();
        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        assert!(!thread.is_locked);

        svc.lock_thread(thread.id).await.unwrap();

        let locked = svc.get_thread(thread.id).await.unwrap();
        assert!(locked.is_locked);
    });
}

#[test]
fn test_list_threads() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let entity_id = Uuid::now_v7();

        // Create 3 threads in the same forum entity.
        for i in 0..3 {
            let nt = NewThread {
                forum_entity_id: entity_id,
                title: format!("Thread #{i}"),
                body: format!("Body for thread #{i}"),
            };
            svc.create_thread(author, &nt).await.unwrap();
        }

        // Also create one in a different entity — it should not appear.
        let other = NewThread {
            forum_entity_id: Uuid::now_v7(),
            title: "Other forum".into(),
            body: "Different entity".into(),
        };
        svc.create_thread(author, &other).await.unwrap();

        let threads = svc.list_threads(entity_id, 10, 0).await.unwrap();
        assert_eq!(threads.len(), 3);

        // Pagination: skip first, take 2.
        let page = svc.list_threads(entity_id, 2, 1).await.unwrap();
        assert_eq!(page.len(), 2);
    });
}

#[test]
fn test_list_posts() {
    block_on(async {
        let svc = make_service();
        let author = UserId::new();
        let new_thread = sample_new_thread();
        let thread = svc.create_thread(author, &new_thread).await.unwrap();

        // The thread already has 1 initial post. Add 2 more.
        for i in 0..2 {
            let reply = NewPost {
                body: format!("Reply #{i}"),
                parent_post_id: None,
            };
            svc.reply(thread.id, UserId::new(), &reply).await.unwrap();
        }

        let posts = svc.list_posts(thread.id, 10, 0).await.unwrap();
        assert_eq!(posts.len(), 3); // 1 initial + 2 replies
    });
}

#[test]
fn test_thread_not_found() {
    block_on(async {
        let svc = make_service();
        let fake_id = ThreadId::new();

        let err = svc.get_thread(fake_id).await.unwrap_err();
        assert!(
            matches!(err, ool_forum::ForumError::ThreadNotFound(_)),
            "expected ForumError::ThreadNotFound, got: {err:?}"
        );
    });
}
