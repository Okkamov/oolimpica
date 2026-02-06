//! Forum business-logic service.
//!
//! [`ForumService`] orchestrates repository calls and enforces invariants
//! such as "cannot reply to a locked thread".

use ool_domain::UserId;
use tracing::instrument;
use uuid::Uuid;

use crate::error::ForumError;
use crate::repository::ForumRepository;
use crate::types::{ForumThread, NewPost, NewThread, Post, ThreadId};

/// High-level service for forum operations.
///
/// Generic over the repository implementation so that production code can
/// use a real database while tests inject an in-memory mock.
pub struct ForumService<R: ForumRepository> {
    repo: R,
}

impl<R: ForumRepository> ForumService<R> {
    /// Create a new `ForumService` backed by the given repository.
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    /// Create a new forum thread with its first post.
    #[instrument(skip(self, new_thread), fields(author = %author_id))]
    pub async fn create_thread(
        &self,
        author_id: UserId,
        new_thread: &NewThread,
    ) -> Result<ForumThread, ForumError> {
        let thread = self.repo.create_thread(author_id, new_thread).await?;
        Ok(thread)
    }

    /// Retrieve a thread by ID, returning an error if not found.
    #[instrument(skip(self))]
    pub async fn get_thread(&self, thread_id: ThreadId) -> Result<ForumThread, ForumError> {
        self.repo
            .find_thread_by_id(thread_id)
            .await?
            .ok_or(ForumError::ThreadNotFound(thread_id))
    }

    /// List threads for a forum entity (community or group) with pagination.
    #[instrument(skip(self))]
    pub async fn list_threads(
        &self,
        forum_entity_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ForumThread>, ForumError> {
        let threads = self
            .repo
            .list_threads(forum_entity_id, limit, offset)
            .await?;
        Ok(threads)
    }

    /// Add a reply to a thread.
    ///
    /// Returns [`ForumError::Locked`] if the thread is currently locked.
    /// Returns [`ForumError::ThreadNotFound`] if the thread does not exist.
    #[instrument(skip(self, new_post), fields(author = %author_id))]
    pub async fn reply(
        &self,
        thread_id: ThreadId,
        author_id: UserId,
        new_post: &NewPost,
    ) -> Result<Post, ForumError> {
        let thread = self
            .repo
            .find_thread_by_id(thread_id)
            .await?
            .ok_or(ForumError::ThreadNotFound(thread_id))?;

        if thread.is_locked {
            return Err(ForumError::Locked(thread_id));
        }

        let post = self
            .repo
            .create_post(thread_id, author_id, new_post)
            .await?;
        Ok(post)
    }

    /// List posts in a thread with pagination.
    #[instrument(skip(self))]
    pub async fn list_posts(
        &self,
        thread_id: ThreadId,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Post>, ForumError> {
        let posts = self.repo.list_posts(thread_id, limit, offset).await?;
        Ok(posts)
    }

    /// Lock a thread so that no new replies can be added.
    #[instrument(skip(self))]
    pub async fn lock_thread(&self, thread_id: ThreadId) -> Result<(), ForumError> {
        // Ensure the thread exists before locking.
        self.repo
            .find_thread_by_id(thread_id)
            .await?
            .ok_or(ForumError::ThreadNotFound(thread_id))?;

        self.repo.lock_thread(thread_id).await?;
        Ok(())
    }

    /// Pin a thread to the top of forum listings.
    #[instrument(skip(self))]
    pub async fn pin_thread(&self, thread_id: ThreadId) -> Result<(), ForumError> {
        // Ensure the thread exists before pinning.
        self.repo
            .find_thread_by_id(thread_id)
            .await?
            .ok_or(ForumError::ThreadNotFound(thread_id))?;

        self.repo.pin_thread(thread_id).await?;
        Ok(())
    }
}
