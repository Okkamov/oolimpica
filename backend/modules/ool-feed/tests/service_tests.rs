//! Integration-style tests for [`FeedService`].
//!
//! Uses an in-memory mock repository backed by `Arc<Mutex<Vec<FeedItem>>>`.

use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_domain::user::UserId;
use ool_feed::repository::FeedRepository;
use ool_feed::service::FeedService;
use ool_feed::types::{FeedEventType, FeedItem, FeedPage, FeedQuery};
use uuid::Uuid;

/// In-memory feed repository for testing.
struct MockFeedRepo {
    items: Arc<Mutex<Vec<FeedItem>>>,
}

impl MockFeedRepo {
    fn new() -> Self {
        Self {
            items: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl FeedRepository for MockFeedRepo {
    async fn insert_item(&self, item: &FeedItem) -> Result<(), DbError> {
        let mut store = self.items.lock().unwrap();
        store.push(item.clone());
        // Keep sorted newest-first by created_at.
        store.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(())
    }

    async fn get_feed(&self, query: &FeedQuery) -> Result<FeedPage, DbError> {
        let store = self.items.lock().unwrap();

        let filtered: Vec<&FeedItem> = store
            .iter()
            .filter(|item| item.user_id == query.user_id)
            .filter(|item| match query.cursor {
                Some(cursor) => item.created_at < cursor,
                None => true,
            })
            .collect();

        let limit = query.limit as usize;
        let page_items: Vec<FeedItem> = filtered.iter().take(limit).cloned().cloned().collect();

        let next_cursor = if filtered.len() > limit {
            page_items.last().map(|item| item.created_at)
        } else {
            None
        };

        Ok(FeedPage {
            items: page_items,
            next_cursor,
        })
    }
}

/// Helper: create a feed item with a specific timestamp.
fn make_item(user_id: UserId, actor_id: UserId, ts: DateTime<Utc>) -> FeedItem {
    FeedItem {
        id: Uuid::now_v7(),
        user_id,
        event_type: FeedEventType::ActivityCreated,
        actor_id,
        target_id: Uuid::now_v7(),
        metadata: serde_json::json!({}),
        created_at: ts,
    }
}

#[test]
fn test_record_event_creates_feed_item() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockFeedRepo::new();
        let service = FeedService::new(repo);

        let user_id = UserId::new();
        let actor_id = UserId::new();
        let target_id = Uuid::now_v7();

        let item = service
            .record_event(
                user_id,
                FeedEventType::ActivityCreated,
                actor_id,
                target_id,
                serde_json::json!({"name": "Morning Run"}),
            )
            .await
            .expect("record_event should succeed");

        assert_eq!(item.user_id, user_id);
        assert_eq!(item.actor_id, actor_id);
        assert_eq!(item.target_id, target_id);
        assert_eq!(item.event_type, FeedEventType::ActivityCreated);
        assert_eq!(item.metadata["name"], "Morning Run");
    });
}

#[test]
fn test_pagination_with_cursor() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockFeedRepo::new();
        let items_store = Arc::clone(&repo.items);
        let service = FeedService::new(repo);

        let user_id = UserId::new();
        let actor_id = UserId::new();

        // Insert 5 items with staggered timestamps.
        let base = Utc::now();
        for i in 0..5 {
            let ts = base + chrono::Duration::seconds(i);
            let item = make_item(user_id, actor_id, ts);
            items_store.lock().unwrap().push(item);
        }
        // Sort newest-first.
        items_store
            .lock()
            .unwrap()
            .sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // First page: limit 2.
        let page1 = service
            .get_user_feed(user_id, None, 2)
            .await
            .expect("get_user_feed page 1");
        assert_eq!(page1.items.len(), 2);
        assert!(page1.next_cursor.is_some(), "should have a next cursor");

        // Second page using cursor from first.
        let page2 = service
            .get_user_feed(user_id, page1.next_cursor, 2)
            .await
            .expect("get_user_feed page 2");
        assert_eq!(page2.items.len(), 2);
        assert!(page2.next_cursor.is_some(), "should have a next cursor");

        // Third page: only 1 item remaining.
        let page3 = service
            .get_user_feed(user_id, page2.next_cursor, 2)
            .await
            .expect("get_user_feed page 3");
        assert_eq!(page3.items.len(), 1);
        assert!(page3.next_cursor.is_none(), "no more pages");

        // Items should be in descending order across all pages.
        let all: Vec<DateTime<Utc>> = page1
            .items
            .iter()
            .chain(page2.items.iter())
            .chain(page3.items.iter())
            .map(|i| i.created_at)
            .collect();
        for window in all.windows(2) {
            assert!(window[0] >= window[1], "items must be newest-first");
        }
    });
}

#[test]
fn test_empty_feed() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockFeedRepo::new();
        let service = FeedService::new(repo);

        let user_id = UserId::new();
        let page = service
            .get_user_feed(user_id, None, 10)
            .await
            .expect("empty feed should succeed");

        assert!(page.items.is_empty(), "feed should be empty");
        assert!(page.next_cursor.is_none(), "no cursor for empty feed");
    });
}

#[test]
fn test_limit_is_respected() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockFeedRepo::new();
        let items_store = Arc::clone(&repo.items);
        let service = FeedService::new(repo);

        let user_id = UserId::new();
        let actor_id = UserId::new();

        // Insert 10 items.
        let base = Utc::now();
        for i in 0..10 {
            let ts = base + chrono::Duration::seconds(i);
            let item = make_item(user_id, actor_id, ts);
            items_store.lock().unwrap().push(item);
        }
        items_store
            .lock()
            .unwrap()
            .sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // Request with limit 3.
        let page = service
            .get_user_feed(user_id, None, 3)
            .await
            .expect("get_user_feed with limit");
        assert_eq!(page.items.len(), 3, "should return exactly `limit` items");
        assert!(
            page.next_cursor.is_some(),
            "should have next_cursor when more items exist"
        );
    });
}
