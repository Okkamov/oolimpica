//! Repository trait for feed persistence.
//!
//! The [`FeedRepository`] trait is defined locally (not in `ool-db`) because
//! feed storage is an implementation detail of this module and may use
//! different backends (Postgres, Redis, in-memory) depending on the phase.

use ool_db::DbError;

use crate::types::{FeedItem, FeedPage, FeedQuery};

/// Persistence abstraction for feed items.
///
/// Implementors provide storage and retrieval of [`FeedItem`]s. The trait
/// is generic enough to back both SQL and in-memory implementations.
pub trait FeedRepository: Send + Sync {
    /// Persist a single feed item.
    fn insert_item(
        &self,
        item: &FeedItem,
    ) -> impl std::future::Future<Output = Result<(), DbError>> + Send;

    /// Retrieve a paginated feed for the given query parameters.
    ///
    /// Items are returned newest-first. When a cursor is provided, only items
    /// with `created_at` strictly before the cursor are included.
    fn get_feed(
        &self,
        query: &FeedQuery,
    ) -> impl std::future::Future<Output = Result<FeedPage, DbError>> + Send;
}
