//! Tag Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, WorkspaceId};
use koreos_domain::tag::{Tag, TagCategory};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait TagRepositoryTrait: Send + Sync {
    async fn create(&self, tag: &Tag) -> Result<()>;
    async fn get(&self, id: &EntityId) -> Result<Option<Tag>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Tag>>;
    async fn update(&self, tag: &Tag) -> Result<()>;
    async fn delete(&self, id: &EntityId) -> Result<()>;
    async fn get_by_name(&self, workspace_id: &WorkspaceId, name: &str) -> Result<Option<Tag>>;
}

pub struct TagRepository {
    base: BaseRepository,
}

impl TagRepository {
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
impl TagRepositoryTrait for TagRepository {
    async fn create(&self, tag: &Tag) -> Result<()> {
        query(
            r#"
            INSERT INTO tags (
                id, workspace_id, name, color, description,
                category, usage_count, is_system, created_by,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(tag.id.to_string())
        .bind(tag.workspace_id.to_string())
        .bind(&tag.name)
        .bind(&tag.color)
        .bind(&tag.description)
        .bind(tag.category.to_string())
        .bind(tag.usage_count)
        .bind(tag.is_system)
        .bind(tag.created_by.to_string())
        .bind(tag.created_at)
        .bind(tag.updated_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &EntityId) -> Result<Option<Tag>> {
        let row = query_as::<_, TagRow>(
            r#"
            SELECT id, workspace_id, name, color, description,
                   category, usage_count, is_system, created_by,
                   created_at, updated_at
            FROM tags
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Tag>> {
        let rows = query_as::<_, TagRow>(
            r#"
            SELECT id, workspace_id, name, color, description,
                   category, usage_count, is_system, created_by,
                   created_at, updated_at
            FROM tags
            WHERE workspace_id = ?
            ORDER BY usage_count DESC, name ASC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, tag: &Tag) -> Result<()> {
        query(
            r#"
            UPDATE tags
            SET name = ?, color = ?, description = ?,
                category = ?, usage_count = ?, is_system = ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&tag.name)
        .bind(&tag.color)
        .bind(&tag.description)
        .bind(tag.category.to_string())
        .bind(tag.usage_count)
        .bind(tag.is_system)
        .bind(tag.updated_at)
        .bind(tag.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &EntityId) -> Result<()> {
        query(
            r#"
            DELETE FROM tags
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_by_name(&self, workspace_id: &WorkspaceId, name: &str) -> Result<Option<Tag>> {
        let row = query_as::<_, TagRow>(
            r#"
            SELECT id, workspace_id, name, color, description,
                   category, usage_count, is_system, created_by,
                   created_at, updated_at
            FROM tags
            WHERE workspace_id = ? AND name = ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(name)
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }
}

#[derive(FromRow)]
struct TagRow {
    id: String,
    workspace_id: String,
    name: String,
    color: Option<String>,
    description: Option<String>,
    category: String,
    usage_count: u32,
    is_system: bool,
    created_by: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<TagRow> for Tag {
    fn from(row: TagRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            color: row.color,
            description: row.description,
            category: match row.category.as_str() {
                "general" => TagCategory::General,
                "priority" => TagCategory::Priority,
                "status" => TagCategory::Status,
                "type" => TagCategory::Type,
                "component" => TagCategory::Component,
                "team" => TagCategory::Team,
                "feature" => TagCategory::Feature,
                "bug" => TagCategory::Bug,
                "enhancement" => TagCategory::Enhancement,
                "documentation" => TagCategory::Documentation,
                "custom" => TagCategory::Custom,
                _ => TagCategory::General,
            },
            usage_count: row.usage_count,
            is_system: row.is_system,
            created_by: koreos_common::id::EntityId::parse(&row.created_by).unwrap(),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}