//! Document Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{DocumentId, EntityId, ProjectId, WorkspaceId};
use koreos_domain::document::{Document, DocumentMetadata, DocumentSettings, DocumentStatus, DocumentType};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait DocumentRepositoryTrait: Send + Sync {
    async fn create(&self, document: &Document) -> Result<()>;
    async fn get(&self, id: &DocumentId) -> Result<Option<Document>>;
    async fn list(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<Vec<Document>>;
    async fn update(&self, document: &Document) -> Result<()>;
    async fn delete(&self, id: &DocumentId) -> Result<()>;
    async fn search(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>) -> Result<Vec<Document>>;
}

pub struct DocumentRepository {
    base: BaseRepository,
}

impl DocumentRepository {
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
impl DocumentRepositoryTrait for DocumentRepository {
    async fn create(&self, document: &Document) -> Result<()> {
        let tags_json = serde_json::to_string(&document.tags)?;
        let custom_fields_json = serde_json::to_string(&document.custom_fields)?;
        let metadata_json = serde_json::to_string(&document.metadata)?;
        let settings_json = serde_json::to_string(&document.settings)?;

        query(
            r#"
            INSERT INTO documents (
                id, workspace_id, project_id, title, content, description,
                document_type, status, author_id, last_editor_id,
                tags, custom_fields, metadata, settings,
                version, is_published, published_at,
                created_at, updated_at, deleted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(document.id.to_string())
        .bind(document.workspace_id.to_string())
        .bind(document.project_id.map(|id| id.to_string()))
        .bind(&document.title)
        .bind(&document.content)
        .bind(&document.description)
        .bind(document.document_type.to_string())
        .bind(document.status.to_string())
        .bind(document.author_id.to_string())
        .bind(document.last_editor_id.to_string())
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&settings_json)
        .bind(document.version as i64)
        .bind(document.is_published)
        .bind(document.published_at)
        .bind(document.created_at)
        .bind(document.updated_at)
        .bind(document.deleted_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &DocumentId) -> Result<Option<Document>> {
        let row = query_as::<_, DocumentRow>(
            r#"
            SELECT id, workspace_id, project_id, title, content, description,
                   document_type, status, author_id, last_editor_id,
                   tags, custom_fields, metadata, settings,
                   version, is_published, published_at,
                   created_at, updated_at, deleted_at
            FROM documents
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<Vec<Document>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            r#"
            SELECT id, workspace_id, project_id, title, content, description,
                   document_type, status, author_id, last_editor_id,
                   tags, custom_fields, metadata, settings,
                   version, is_published, published_at,
                   created_at, updated_at, deleted_at
            FROM documents
            WHERE workspace_id = ? AND deleted_at IS NULL
            "#
        );
        query_builder.push_bind(workspace_id.to_string());

        if let Some(pid) = project_id {
            query_builder.push(" AND project_id = ");
            query_builder.push_bind(pid.to_string());
        }

        query_builder.push(" ORDER BY updated_at DESC");

        let rows = query_builder
            .build_query_as::<DocumentRow>()
            .fetch_all(self.pool())
            .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, document: &Document) -> Result<()> {
        let tags_json = serde_json::to_string(&document.tags)?;
        let custom_fields_json = serde_json::to_string(&document.custom_fields)?;
        let metadata_json = serde_json::to_string(&document.metadata)?;
        let settings_json = serde_json::to_string(&document.settings)?;

        query(
            r#"
            UPDATE documents
            SET title = ?, content = ?, description = ?,
                document_type = ?, status = ?, last_editor_id = ?,
                tags = ?, custom_fields = ?, metadata = ?, settings = ?,
                version = ?, is_published = ?, published_at = ?,
                updated_at = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&document.title)
        .bind(&document.content)
        .bind(&document.description)
        .bind(document.document_type.to_string())
        .bind(document.status.to_string())
        .bind(document.last_editor_id.to_string())
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&settings_json)
        .bind(document.version as i64)
        .bind(document.is_published)
        .bind(document.published_at)
        .bind(document.updated_at)
        .bind(document.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &DocumentId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE documents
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

    async fn search(&self, workspace_id: &WorkspaceId, query_str: &str, limit: Option<usize>) -> Result<Vec<Document>> {
        let limit = limit.unwrap_or(20);
        let search_pattern = format!("%{}%", query_str);

        let rows = query_as::<_, DocumentRow>(
            r#"
            SELECT id, workspace_id, project_id, title, content, description,
                   document_type, status, author_id, last_editor_id,
                   tags, custom_fields, metadata, settings,
                   version, is_published, published_at,
                   created_at, updated_at, deleted_at
            FROM documents
            WHERE workspace_id = ? AND deleted_at IS NULL
            AND (title LIKE ? OR content LIKE ? OR description LIKE ?)
            ORDER BY
                CASE WHEN title LIKE ? THEN 0 ELSE 1 END,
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
struct DocumentRow {
    id: String,
    workspace_id: String,
    project_id: Option<String>,
    title: String,
    content: String,
    description: Option<String>,
    document_type: String,
    status: String,
    author_id: String,
    last_editor_id: String,
    tags: String,
    custom_fields: String,
    metadata: String,
    settings: String,
    version: i32,
    is_published: bool,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<DocumentRow> for Document {
    fn from(row: DocumentRow) -> Self {
        Self {
            id: DocumentId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            project_id: row.project_id.map(|s| koreos_common::id::ProjectId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            title: row.title,
            content: row.content,
            description: row.description,
            document_type: match row.document_type.as_str() {
                "markdown" => DocumentType::Markdown,
                "text" => DocumentType::Text,
                "code" => DocumentType::Code,
                "specification" => DocumentType::Specification,
                "requirements" => DocumentType::Requirements,
                "design" => DocumentType::Design,
                "architecture" => DocumentType::Architecture,
                "meeting_notes" => DocumentType::MeetingNotes,
                "decision_log" => DocumentType::DecisionLog,
                "runbook" => DocumentType::Runbook,
                "custom" => DocumentType::Custom,
                _ => DocumentType::Markdown,
            },
            status: match row.status.as_str() {
                "draft" => DocumentStatus::Draft,
                "in_review" => DocumentStatus::InReview,
                "published" => DocumentStatus::Published,
                "archived" => DocumentStatus::Archived,
                "deleted" => DocumentStatus::Deleted,
                _ => DocumentStatus::Draft,
            },
            author_id: koreos_common::id::EntityId::parse(&row.author_id).unwrap(),
            last_editor_id: koreos_common::id::EntityId::parse(&row.last_editor_id).unwrap(),
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            settings: serde_json::from_str(&row.settings).unwrap_or_default(),
            version: row.version as u32,
            is_published: row.is_published,
            published_at: row.published_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}