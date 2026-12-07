//! Attachment Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId};
use koreos_domain::attachment::{Attachment, AttachmentMetadata, StorageProvider};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait AttachmentRepositoryTrait: Send + Sync {
    async fn create(&self, attachment: &Attachment) -> Result<()>;
    async fn get(&self, id: &EntityId) -> Result<Option<Attachment>>;
    async fn list_for_entity(&self, entity_type: &str, entity_id: &EntityId) -> Result<Vec<Attachment>>;
    async fn update(&self, attachment: &Attachment) -> Result<()>;
    async fn delete(&self, id: &EntityId) -> Result<()>;
}

pub struct AttachmentRepository {
    base: BaseRepository,
}

impl AttachmentRepository {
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
impl AttachmentRepositoryTrait for AttachmentRepository {
    async fn create(&self, attachment: &Attachment) -> Result<()> {
        let metadata_json = serde_json::to_string(&attachment.metadata)?;

        query!(
            r#"
            INSERT INTO attachments (
                id, entity_type, entity_id, file_name, file_size,
                mime_type, storage_path, storage_provider,
                checksum, uploaded_by, metadata,
                created_at, deleted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            attachment.id.to_string(),
            attachment.entity_type,
            attachment.entity_id.to_string(),
            attachment.file_name,
            attachment.file_size,
            attachment.mime_type,
            attachment.storage_path,
            attachment.storage_provider.to_string(),
            attachment.checksum,
            attachment.uploaded_by.to_string(),
            metadata_json,
            attachment.created_at,
            attachment.deleted_at,
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &EntityId) -> Result<Option<Attachment>> {
        let row = query_as!(
            AttachmentRow,
            r#"
            SELECT id, entity_type, entity_id, file_name, file_size,
                   mime_type, storage_path, storage_provider,
                   checksum, uploaded_by, metadata,
                   created_at, deleted_at
            FROM attachments
            WHERE id = ? AND deleted_at IS NULL
            "#,
            id.to_string()
        )
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_for_entity(&self, entity_type: &str, entity_id: &EntityId) -> Result<Vec<Attachment>> {
        let rows = query_as!(
            AttachmentRow,
            r#"
            SELECT id, entity_type, entity_id, file_name, file_size,
                   mime_type, storage_path, storage_provider,
                   checksum, uploaded_by, metadata,
                   created_at, deleted_at
            FROM attachments
            WHERE entity_type = ? AND entity_id = ? AND deleted_at IS NULL
            ORDER BY created_at DESC
            "#,
            entity_type,
            entity_id.to_string()
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, attachment: &Attachment) -> Result<()> {
        let metadata_json = serde_json::to_string(&attachment.metadata)?;

        query!(
            r#"
            UPDATE attachments
            SET file_name = ?, file_size = ?, mime_type = ?,
                storage_path = ?, storage_provider = ?,
                checksum = ?, metadata = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
            attachment.file_name,
            attachment.file_size,
            attachment.mime_type,
            attachment.storage_path,
            attachment.storage_provider.to_string(),
            attachment.checksum,
            metadata_json,
            attachment.id.to_string(),
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &EntityId) -> Result<()> {
        query!(
            r#"
            UPDATE attachments
            SET deleted_at = ?
            WHERE id = ?
            "#,
            chrono::Utc::now(),
            id.to_string(),
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

struct AttachmentRow {
    id: String,
    entity_type: String,
    entity_id: String,
    file_name: String,
    file_size: u64,
    mime_type: String,
    storage_path: String,
    storage_provider: String,
    checksum: Option<String>,
    uploaded_by: String,
    metadata: String,
    created_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<AttachmentRow> for Attachment {
    fn from(row: AttachmentRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse_str(&row.id).unwrap(),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse_str(&row.entity_id).unwrap(),
            file_name: row.file_name,
            file_size: row.file_size,
            mime_type: row.mime_type,
            storage_path: row.storage_path,
            storage_provider: match row.storage_provider.as_str() {
                "local" => StorageProvider::Local,
                "s3" => StorageProvider::S3,
                "gcs" => StorageProvider::Gcs,
                "azure" => StorageProvider::Azure,
                "custom" => StorageProvider::Custom,
                _ => StorageProvider::Local,
            },
            checksum: row.checksum,
            uploaded_by: koreos_common::id::EntityId::parse_str(&row.uploaded_by).unwrap(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
            deleted_at: row.deleted_at,
        }
    }
}