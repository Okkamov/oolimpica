//! Tests for the messaging service with a mock repository.

use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use ool_db::DbError;
use ool_domain::UserId;
use ool_messaging::repository::MessagingRepository;
use ool_messaging::service::MessagingService;
use ool_messaging::types::{
    Conversation, ConversationId, ConversationType, Message, NewMessage, MAX_MESSAGE_LENGTH,
};

// ── Mock Repository ─────────────────────────────────────────────────────

/// In-memory mock implementation of [`MessagingRepository`].
#[derive(Debug, Clone, Default)]
struct MockMessagingRepo {
    conversations: Arc<Mutex<Vec<Conversation>>>,
    messages: Arc<Mutex<Vec<Message>>>,
}

impl MessagingRepository for MockMessagingRepo {
    async fn create_conversation(
        &self,
        conv: &Conversation,
    ) -> Result<Conversation, DbError> {
        let mut convs = self.conversations.lock().unwrap();
        convs.push(conv.clone());
        Ok(conv.clone())
    }

    async fn find_conversation_by_id(
        &self,
        id: ConversationId,
    ) -> Result<Option<Conversation>, DbError> {
        let convs = self.conversations.lock().unwrap();
        Ok(convs.iter().find(|c| c.id == id).cloned())
    }

    async fn list_user_conversations(
        &self,
        user_id: UserId,
        limit: u32,
    ) -> Result<Vec<Conversation>, DbError> {
        let convs = self.conversations.lock().unwrap();
        let result: Vec<Conversation> = convs
            .iter()
            .filter(|c| c.participants.contains(&user_id))
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn send_message(&self, msg: &Message) -> Result<Message, DbError> {
        let mut msgs = self.messages.lock().unwrap();
        msgs.push(msg.clone());
        Ok(msg.clone())
    }

    async fn list_messages(
        &self,
        conversation_id: ConversationId,
        limit: u32,
        before: Option<DateTime<Utc>>,
    ) -> Result<Vec<Message>, DbError> {
        let msgs = self.messages.lock().unwrap();
        let result: Vec<Message> = msgs
            .iter()
            .filter(|m| m.conversation_id == conversation_id)
            .filter(|m| match before {
                Some(ts) => m.created_at < ts,
                None => true,
            })
            .take(limit as usize)
            .cloned()
            .collect();
        Ok(result)
    }
}

// ── Tests ───────────────────────────────────────────────────────────────

#[test]
fn test_create_dm() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();

        let conv = service.create_dm(user_a, user_b).await.unwrap();

        assert_eq!(conv.conversation_type, ConversationType::DirectMessage);
        assert!(conv.name.is_none());
        assert_eq!(conv.participants.len(), 2);
        assert!(conv.participants.contains(&user_a));
        assert!(conv.participants.contains(&user_b));

        // Verify stored in repo.
        let stored = repo.conversations.lock().unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, conv.id);
    });
}

#[test]
fn test_create_group_chat() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let creator = UserId::new();
        let member_a = UserId::new();
        let member_b = UserId::new();

        let conv = service
            .create_group_chat(
                creator,
                vec![member_a, member_b],
                "Test Group".to_string(),
            )
            .await
            .unwrap();

        assert_eq!(conv.conversation_type, ConversationType::GroupChat);
        assert_eq!(conv.name.as_deref(), Some("Test Group"));
        assert_eq!(conv.participants.len(), 3);
        assert!(conv.participants.contains(&creator));
        assert!(conv.participants.contains(&member_a));
        assert!(conv.participants.contains(&member_b));

        // Creator included even if not in the initial list.
        let stored = repo.conversations.lock().unwrap();
        assert_eq!(stored.len(), 1);
    });
}

#[test]
fn test_send_message_in_conversation() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();

        let conv = service.create_dm(user_a, user_b).await.unwrap();

        let new_msg = NewMessage {
            body: "Hello, world!".to_string(),
        };
        let msg = service
            .send_message(conv.id, user_a, new_msg)
            .await
            .unwrap();

        assert_eq!(msg.conversation_id, conv.id);
        assert_eq!(msg.sender_id, user_a);
        assert_eq!(msg.body, "Hello, world!");
        assert!(!msg.is_edited);

        // Verify stored in repo.
        let stored = repo.messages.lock().unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, msg.id);
    });
}

#[test]
fn test_non_participant_cannot_send() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();
        let outsider = UserId::new();

        let conv = service.create_dm(user_a, user_b).await.unwrap();

        let new_msg = NewMessage {
            body: "I shouldn't be here".to_string(),
        };
        let result = service.send_message(conv.id, outsider, new_msg).await;

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            matches!(err, ool_messaging::error::MessagingError::NotParticipant(_)),
            "expected NotParticipant, got: {err:?}"
        );

        // No message should have been stored.
        let stored = repo.messages.lock().unwrap();
        assert!(stored.is_empty());
    });
}

#[test]
fn test_message_too_long_rejected() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();

        let conv = service.create_dm(user_a, user_b).await.unwrap();

        // Build a body that exceeds the limit.
        let long_body = "x".repeat(MAX_MESSAGE_LENGTH + 1);
        let new_msg = NewMessage { body: long_body };
        let result = service.send_message(conv.id, user_a, new_msg).await;

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(
            matches!(err, ool_messaging::error::MessagingError::MessageTooLong { .. }),
            "expected MessageTooLong, got: {err:?}"
        );

        // No message should have been stored.
        let stored = repo.messages.lock().unwrap();
        assert!(stored.is_empty());
    });
}

#[test]
fn test_list_messages() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();

        let conv = service.create_dm(user_a, user_b).await.unwrap();

        // Send several messages.
        for i in 0..5 {
            let new_msg = NewMessage {
                body: format!("Message {i}"),
            };
            service
                .send_message(conv.id, user_a, new_msg)
                .await
                .unwrap();
        }

        let messages = service
            .get_messages(conv.id, user_a, 10, None)
            .await
            .unwrap();
        assert_eq!(messages.len(), 5);
        assert_eq!(messages[0].body, "Message 0");
        assert_eq!(messages[4].body, "Message 4");
    });
}

#[test]
fn test_list_conversations() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let repo = MockMessagingRepo::default();
        let service = MessagingService::new(repo.clone());

        let user_a = UserId::new();
        let user_b = UserId::new();
        let user_c = UserId::new();

        // Create two conversations for user_a.
        service.create_dm(user_a, user_b).await.unwrap();
        service
            .create_group_chat(user_a, vec![user_b, user_c], "Group".to_string())
            .await
            .unwrap();

        // Create a conversation that user_a is NOT part of.
        service.create_dm(user_b, user_c).await.unwrap();

        let conversations = service.get_conversations(user_a, 10).await.unwrap();
        assert_eq!(conversations.len(), 2);

        // user_b should see all three.
        let b_convs = service.get_conversations(user_b, 10).await.unwrap();
        assert_eq!(b_convs.len(), 3);
    });
}
