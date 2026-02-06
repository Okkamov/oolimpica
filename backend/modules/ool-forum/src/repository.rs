//! Repository trait defining the persistence interface for forum data.

use ool_db::DbError;
use ool_domain::UserId;
use uuid::Uuid;

use crate::types::{ForumThread, NewPost, NewThread, Post, ThreadId};

/// Persistence interface for forum threads and posts.
///
/// Implementations may target PostgreSQL (via `sqlx`), an in-memory store
/// for testing, or any other backend.
pub trait ForumRepository: Send + Sync {
    /// Create a new thread and its initial post, returning the thread.
    fn create_thread(
        &self,
        author_id: UserId,
        new: &NewThread,
    ) -> impl std::future::Future<Output = Result<ForumThread, DbError>> + Send;

    /// Look up a thread by its ID.
    fn find_thread_by_id(
        &self,
        id: ThreadId,
    ) -> impl std::future::Future<Output = Result<Option<ForumThread>, DbError>> + Send;

    /// List threads for a given forum entity (community or group), with pagination.
    fn list_threads(
        &self,
        forum_entity_id: Uuid,
        limit: u32,
        offset: u32,
    ) -> impl std::future::Future<Output = Result<Vec<ForumThread>, DbError>> + Send;

    /// Create a new post (reply) in a thread.
    fn create_post(
        &self,
        thread_id: ThreadId,
        author_id: UserId,
        new: &NewPost,
    ) -> impl std::future::Future<Output = Result<Post, DbError>> + Send;

    /// List posts in a thread, with pagination.
    fn list_posts(
        &self,
        thread_id: ThreadId,
        limit: u32,
        offset: u32,
    ) -> impl std::future::Future<Output = Result<Vec<Post>, DbError>> + Send;

    /// Lock a thread, preventing new replies.
    fn lock_thread(
        &self,
        id: ThreadId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// Pin a thread to the top of listings.
    fn pin_thread(
        &self,
        id: ThreadId,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;
}
