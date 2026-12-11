//! Comment Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId};
use koreos_domain::comment::{Comment, CommentThread};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait CommentRepositoryTrait: Send + Sync {
    async fn create(&self, comment: &Comment) -> Result<()>;
    async fn get(&self, id: &EntityId) -> Result<Option<Comment>>;
    async fn list_for_entity(&self, entity_type: &str, entity_id: &EntityId) -> Result<Vec<Comment>>;
    async fn update(&self, comment: &Comment) -> Result<()>;
    async fn delete(&self, id: &EntityId) -> Result<()>;
    async fn get_thread(&self, entity_type: &str, entity_id: &EntityId) -> Result<CommentThread>;
}

pub struct CommentRepository {
    base: BaseRepository,
}

impl CommentRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            base: BaseRepository::new(pool),
        }
    }

    fn pool(&self) -> &SqlitePool {
        self.base.pool().as_pool()
    }
}

#[async_trait]
impl CommentRepositoryTrait for CommentRepository {
    async fn create(&self, comment: &Comment) -> Result<()> {
        let mentions_json = serde_json::to_string(&comment.mentions)?;
        let reactions_json = serde_json::to_string(&comment.reactions)?;
        let metadata_json = serde_json::to_string(&comment.metadata)?;

        query(
            r#"
            INSERT INTO comments (
                id, entity_type, entity_id, author_id, content,
                parent_comment_id, mentions, reactions,
                is_edited, is_pinned, metadata,
                created_at, updated_at, deleted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(comment.id.to_string())
        .bind(&comment.entity_type)
        .bind(comment.entity_id.to_string())
        .bind(comment.author_id.to_string())
        .bind(&comment.content)
        .bind(comment.parent_comment_id.map(|id| id.to_string()))
        .bind(&mentions_json)
        .bind(&reactions_json)
        .bind(comment.is_edited)
        .bind(comment.is_pinned)
        .bind(&metadata_json)
        .bind(comment.created_at)
        .bind(comment.updated_at)
        .bind(comment.deleted_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &EntityId) -> Result<Option<Comment>> {
        let row = query_as::<_, CommentRow>(
            r#"
            SELECT id, entity_type, entity_id, author_id, content,
                   parent_comment_id, mentions, reactions,
                   is_edited, is_pinned, metadata,
                   created_at, updated_at, deleted_at
            FROM comments
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_for_entity(&self, entity_type: &str, entity_id: &EntityId) -> Result<Vec<Comment>> {
        let rows = query_as::<_, CommentRow>(
            r#"
            SELECT id, entity_type, entity_id, author_id, content,
                   parent_comment_id, mentions, reactions,
                   is_edited, is_pinned, metadata,
                   created_at, updated_at, deleted_at
            FROM comments
            WHERE entity_type = ? AND entity_id = ? AND deleted_at IS NULL
            ORDER BY created_at ASC
            "#,
        )
        .bind(entity_type)
        .bind(entity_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, comment: &Comment) -> Result<()> {
        let mentions_json = serde_json::to_string(&comment.mentions)?;
        let reactions_json = serde_json::to_string(&comment.reactions)?;
        let metadata_json = serde_json::to_string(&comment.metadata)?;

        query(
            r#"
            UPDATE comments
            SET content = ?, parent_comment_id = ?,
                mentions = ?, reactions = ?,
                is_edited = ?, is_pinned = ?, metadata = ?,
                updated_at = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&comment.content)
        .bind(comment.parent_comment_id.map(|id| id.to_string()))
        .bind(&mentions_json)
        .bind(&reactions_json)
        .bind(comment.is_edited)
        .bind(comment.is_pinned)
        .bind(&metadata_json)
        .bind(comment.updated_at)
        .bind(comment.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &EntityId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE comments
            SET deleted_at = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_thread(&self, entity_type: &str, entity_id: &EntityId) -> Result<CommentThread> {
        let comments = self.list_for_entity(entity_type, entity_id).await?;
        let total_count = comments.len() as u32;
        let unread_count = 0; // TODO: implement unread tracking
        let last_activity_at = comments.last().map(|c| c.created_at).unwrap_or_else(chrono::Utc::now);

        Ok(CommentThread {
            root_comment_id: comments.first().map(|c| c.id).unwrap_or_else(|| koreos_common::id::EntityId::new_v7()),
            entity_type: entity_type.to_string(),
            entity_id: *entity_id,
            comments,
            total_count,
            unread_count,
            last_activity_at,
        })
    }
}

#[derive(FromRow)]
struct CommentRow {
    id: String,
    entity_type: String,
    entity_id: String,
    author_id: String,
    content: String,
    parent_comment_id: Option<String>,
    mentions: String,
    reactions: String,
    is_edited: bool,
    is_pinned: bool,
    metadata: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<CommentRow> for Comment {
    fn from(row: CommentRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse(&row.entity_id).unwrap(),
            author_id: koreos_common::id::EntityId::parse(&row.author_id).unwrap(),
            content: row.content,
            parent_comment_id: row.parent_comment_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            mentions: serde_json::from_str(&row.mentions).unwrap_or_default(),
            reactions: serde_json::from_str(&row.reactions).unwrap_or_default(),
            is_edited: row.is_edited,
            is_pinned: row.is_pinned,
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}