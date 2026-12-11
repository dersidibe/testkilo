//! Knowledge Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, KnowledgeCollectionId, KnowledgeItemId, WorkspaceId};
use koreos_domain::knowledge::{KnowledgeCollection, KnowledgeCollectionSettings, KnowledgeItem, KnowledgeItemStatus, KnowledgeRelation, KnowledgeTag};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait KnowledgeRepositoryTrait: Send + Sync {
    async fn create_collection(&self, collection: &KnowledgeCollection) -> Result<()>;
    async fn get_collection(&self, id: &KnowledgeCollectionId) -> Result<Option<KnowledgeCollection>>;
    async fn list_collections(&self, workspace_id: &WorkspaceId) -> Result<Vec<KnowledgeCollection>>;
    async fn update_collection(&self, collection: &KnowledgeCollection) -> Result<()>;
    async fn delete_collection(&self, id: &KnowledgeCollectionId) -> Result<()>;

    async fn create_item(&self, item: &KnowledgeItem) -> Result<()>;
    async fn get_item(&self, id: &KnowledgeItemId) -> Result<Option<KnowledgeItem>>;
    async fn list_items(&self, workspace_id: &WorkspaceId, collection_id: Option<&KnowledgeCollectionId>) -> Result<Vec<KnowledgeItem>>;
    async fn update_item(&self, item: &KnowledgeItem) -> Result<()>;
    async fn delete_item(&self, id: &KnowledgeItemId) -> Result<()>;
    async fn search_items(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>) -> Result<Vec<KnowledgeItem>>;
}

pub struct KnowledgeRepository {
    base: BaseRepository,
}

impl KnowledgeRepository {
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
impl KnowledgeRepositoryTrait for KnowledgeRepository {
    async fn create_collection(&self, collection: &KnowledgeCollection) -> Result<()> {
        let settings_json = serde_json::to_string(&collection.settings)?;
        let custom_fields_json = serde_json::to_string(&collection.custom_fields)?;

        query(
            r#"
            INSERT INTO knowledge_collections (
                id, workspace_id, name, description, parent_id,
                icon, color, settings, custom_fields,
                position, is_archived, created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(collection.id.to_string())
        .bind(collection.workspace_id.to_string())
        .bind(&collection.name)
        .bind(&collection.description)
        .bind(collection.parent_id.map(|id| id.to_string()))
        .bind(&collection.icon)
        .bind(&collection.color)
        .bind(&settings_json)
        .bind(&custom_fields_json)
        .bind(collection.position)
        .bind(collection.is_archived)
        .bind(collection.created_at)
        .bind(collection.updated_at)
        .bind(collection.deleted_at)
        .bind(collection.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_collection(&self, id: &KnowledgeCollectionId) -> Result<Option<KnowledgeCollection>> {
        let row = query_as::<_, KnowledgeCollectionRow>(
            r#"
            SELECT id, workspace_id, name, description, parent_id,
                   icon, color, settings, custom_fields,
                   position, is_archived, created_at, updated_at, deleted_at, version
            FROM knowledge_collections
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_collections(&self, workspace_id: &WorkspaceId) -> Result<Vec<KnowledgeCollection>> {
        let rows = query_as::<_, KnowledgeCollectionRow>(
            r#"
            SELECT id, workspace_id, name, description, parent_id,
                   icon, color, settings, custom_fields,
                   position, is_archived, created_at, updated_at, deleted_at, version
            FROM knowledge_collections
            WHERE workspace_id = ? AND deleted_at IS NULL
            ORDER BY position ASC, updated_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update_collection(&self, collection: &KnowledgeCollection) -> Result<()> {
        let settings_json = serde_json::to_string(&collection.settings)?;
        let custom_fields_json = serde_json::to_string(&collection.custom_fields)?;

        query(
            r#"
            UPDATE knowledge_collections
            SET name = ?, description = ?, parent_id = ?,
                icon = ?, color = ?, settings = ?, custom_fields = ?,
                position = ?, is_archived = ?, updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&collection.name)
        .bind(&collection.description)
        .bind(collection.parent_id.map(|id| id.to_string()))
        .bind(&collection.icon)
        .bind(&collection.color)
        .bind(&settings_json)
        .bind(&custom_fields_json)
        .bind(collection.position)
        .bind(collection.is_archived)
        .bind(collection.updated_at)
        .bind(collection.version as i64)
        .bind(collection.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete_collection(&self, id: &KnowledgeCollectionId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE knowledge_collections
            SET deleted_at = ?, updated_at = ?, version = version + 1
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

    async fn create_item(&self, item: &KnowledgeItem) -> Result<()> {
        let tags_json = serde_json::to_string(&item.tags)?;
        let backlinks_json = serde_json::to_string(&item.backlinks)?;
        let links_json = serde_json::to_string(&item.links)?;
        let custom_fields_json = serde_json::to_string(&item.custom_fields)?;
        let metadata_json = serde_json::to_string(&item.metadata)?;
        let seo_json = serde_json::to_string(&item.seo)?;

        query(
            r#"
            INSERT INTO knowledge_items (
                id, workspace_id, collection_id, title, content, excerpt,
                status, tags, backlinks, links,
                author_id, last_editor_id, published_at, featured_image,
                custom_fields, metadata, seo,
                word_count, reading_time, is_pinned, is_published,
                created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(item.id.to_string())
        .bind(item.workspace_id.to_string())
        .bind(item.collection_id.to_string())
        .bind(&item.title)
        .bind(&item.content)
        .bind(&item.excerpt)
        .bind(item.status.to_string())
        .bind(&tags_json)
        .bind(&backlinks_json)
        .bind(&links_json)
        .bind(item.author_id.to_string())
        .bind(item.last_editor_id.to_string())
        .bind(item.published_at)
        .bind(&item.featured_image)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&seo_json)
        .bind(item.word_count)
        .bind(item.reading_time)
        .bind(item.is_pinned)
        .bind(item.is_published)
        .bind(item.created_at)
        .bind(item.updated_at)
        .bind(item.deleted_at)
        .bind(item.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_item(&self, id: &KnowledgeItemId) -> Result<Option<KnowledgeItem>> {
        let row = query_as::<_, KnowledgeItemRow>(
            r#"
            SELECT id, workspace_id, collection_id, title, content, excerpt,
                   status, tags, backlinks, links,
                   author_id, last_editor_id, published_at, featured_image,
                   custom_fields, metadata, seo,
                   word_count, reading_time, is_pinned, is_published,
                   created_at, updated_at, deleted_at, version
            FROM knowledge_items
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_items(&self, workspace_id: &WorkspaceId, collection_id: Option<&KnowledgeCollectionId>) -> Result<Vec<KnowledgeItem>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            r#"
            SELECT id, workspace_id, collection_id, title, content, excerpt,
                   status, tags, backlinks, links,
                   author_id, last_editor_id, published_at, featured_image,
                   custom_fields, metadata, seo,
                   word_count, reading_time, is_pinned, is_published,
                   created_at, updated_at, deleted_at, version
            FROM knowledge_items
            WHERE workspace_id = ? AND deleted_at IS NULL
            "#
        );
        query_builder.push_bind(workspace_id.to_string());

        if let Some(cid) = collection_id {
            query_builder.push(" AND collection_id = ");
            query_builder.push_bind(cid.to_string());
        }

        query_builder.push(" ORDER BY is_pinned DESC, updated_at DESC");

        let rows = query_builder
            .build_query_as::<KnowledgeItemRow>()
            .fetch_all(self.pool())
            .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update_item(&self, item: &KnowledgeItem) -> Result<()> {
        let tags_json = serde_json::to_string(&item.tags)?;
        let backlinks_json = serde_json::to_string(&item.backlinks)?;
        let links_json = serde_json::to_string(&item.links)?;
        let custom_fields_json = serde_json::to_string(&item.custom_fields)?;
        let metadata_json = serde_json::to_string(&item.metadata)?;
        let seo_json = serde_json::to_string(&item.seo)?;

        query(
            r#"
            UPDATE knowledge_items
            SET title = ?, content = ?, excerpt = ?, status = ?,
                tags = ?, backlinks = ?, links = ?,
                last_editor_id = ?, published_at = ?, featured_image = ?,
                custom_fields = ?, metadata = ?, seo = ?,
                word_count = ?, reading_time = ?,
                is_pinned = ?, is_published = ?,
                updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&item.title)
        .bind(&item.content)
        .bind(&item.excerpt)
        .bind(item.status.to_string())
        .bind(&tags_json)
        .bind(&backlinks_json)
        .bind(&links_json)
        .bind(item.last_editor_id.to_string())
        .bind(item.published_at)
        .bind(&item.featured_image)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&seo_json)
        .bind(item.word_count)
        .bind(item.reading_time)
        .bind(item.is_pinned)
        .bind(item.is_published)
        .bind(item.updated_at)
        .bind(item.version as i64)
        .bind(item.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete_item(&self, id: &KnowledgeItemId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE knowledge_items
            SET deleted_at = ?, updated_at = ?, version = version + 1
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

    async fn search_items(&self, workspace_id: &WorkspaceId, query_str: &str, limit: Option<usize>) -> Result<Vec<KnowledgeItem>> {
        let limit = limit.unwrap_or(20);
        let search_pattern = format!("%{}%", query_str);

        let rows = query_as::<_, KnowledgeItemRow>(
            r#"
            SELECT id, workspace_id, collection_id, title, content, excerpt,
                   status, tags, backlinks, links,
                   author_id, last_editor_id, published_at, featured_image,
                   custom_fields, metadata, seo,
                   word_count, reading_time, is_pinned, is_published,
                   created_at, updated_at, deleted_at, version
            FROM knowledge_items
            WHERE workspace_id = ? AND deleted_at IS NULL
            AND (title LIKE ? OR content LIKE ? OR excerpt LIKE ?)
            ORDER BY
                CASE WHEN title LIKE ? THEN 0 ELSE 1 END,
                is_pinned DESC,
                updated_at DESC
            LIMIT ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(&search_pattern)
        .bind(&search_pattern)
        .bind(&search_pattern)
        .bind(&search_pattern)
        .bind(limit as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}

#[derive(FromRow)]
struct KnowledgeCollectionRow {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    parent_id: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    settings: String,
    custom_fields: String,
    position: i32,
    is_archived: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<KnowledgeCollectionRow> for KnowledgeCollection {
    fn from(row: KnowledgeCollectionRow) -> Self {
        Self {
            id: KnowledgeCollectionId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            description: row.description,
            parent_id: row.parent_id.map(|s| KnowledgeCollectionId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            icon: row.icon,
            color: row.color,
            settings: serde_json::from_str(&row.settings).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            position: row.position,
            is_archived: row.is_archived,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}

#[derive(FromRow)]
struct KnowledgeItemRow {
    id: String,
    workspace_id: String,
    collection_id: String,
    title: String,
    content: String,
    excerpt: Option<String>,
    status: String,
    tags: String,
    backlinks: String,
    links: String,
    author_id: String,
    last_editor_id: String,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    featured_image: Option<String>,
    custom_fields: String,
    metadata: String,
    seo: String,
    word_count: u32,
    reading_time: u32,
    is_pinned: bool,
    is_published: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<KnowledgeItemRow> for KnowledgeItem {
    fn from(row: KnowledgeItemRow) -> Self {
        Self {
            id: KnowledgeItemId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            collection_id: KnowledgeCollectionId::from(koreos_common::id::EntityId::parse(&row.collection_id).unwrap()),
            title: row.title,
            content: row.content,
            excerpt: row.excerpt,
            status: match row.status.as_str() {
                "draft" => KnowledgeItemStatus::Draft,
                "in_review" => KnowledgeItemStatus::InReview,
                "published" => KnowledgeItemStatus::Published,
                "archived" => KnowledgeItemStatus::Archived,
                "deleted" => KnowledgeItemStatus::Deleted,
                _ => KnowledgeItemStatus::Draft,
            },
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            backlinks: serde_json::from_str(&row.backlinks).unwrap_or_default(),
            links: serde_json::from_str(&row.links).unwrap_or_default(),
            author_id: koreos_common::id::EntityId::parse(&row.author_id).unwrap(),
            last_editor_id: koreos_common::id::EntityId::parse(&row.last_editor_id).unwrap(),
            published_at: row.published_at,
            featured_image: row.featured_image,
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            seo: serde_json::from_str(&row.seo).unwrap_or_default(),
            word_count: row.word_count,
            reading_time: row.reading_time,
            is_pinned: row.is_pinned,
            is_published: row.is_published,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}