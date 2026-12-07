//! Comment Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Generic comment entity (can be attached to any entity type)
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Comment {
    pub id: EntityId,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub author_id: EntityId,
    #[validate(length(min = 1, max = 50000))]
    pub content: String,
    pub parent_comment_id: Option<EntityId>,
    pub mentions: Vec<EntityId>,
    pub reactions: HashMap<String, Vec<EntityId>>, // emoji -> user IDs
    pub is_edited: bool,
    pub is_pinned: bool,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Comment {
    pub fn new(entity_type: String, entity_id: EntityId, author_id: EntityId, content: String) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            entity_type,
            entity_id,
            author_id,
            content,
            parent_comment_id: None,
            mentions: Vec::new(),
            reactions: HashMap::new(),
            is_edited: false,
            is_pinned: false,
            metadata: HashMap::new(),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    pub fn new_reply(entity_type: String, entity_id: EntityId, author_id: EntityId, content: String, parent_comment_id: EntityId) -> Self {
        let mut comment = Self::new(entity_type, entity_id, author_id, content);
        comment.parent_comment_id = Some(parent_comment_id);
        comment
    }
}

/// Comment thread (for threaded discussions)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentThread {
    pub root_comment_id: EntityId,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub comments: Vec<Comment>,
    pub total_count: u32,
    pub unread_count: u32,
    pub last_activity_at: DateTime<Utc>,
}