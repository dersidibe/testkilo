//! Sync Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::sync::Arc;

use crate::BaseRepository;

#[derive(Debug, Clone)]
pub struct SyncOperation {
    pub id: EntityId,
    pub workspace_id: EntityId,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub operation: SyncOperationType,
    pub payload: serde_json::Value,
    pub status: SyncStatus,
    pub retry_count: u32,
    pub last_error: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub acknowledged_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOperationType {
    Create,
    Update,
    Delete,
}
impl std::fmt::Display for SyncOperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncOperationType::Create => write!(f, "create"),
            SyncOperationType::Update => write!(f, "update"),
            SyncOperationType::Delete => write!(f, "delete"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Conflict,
}
impl std::fmt::Display for SyncStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStatus::Pending => write!(f, "pending"),
            SyncStatus::InProgress => write!(f, "in_progress"),
            SyncStatus::Completed => write!(f, "completed"),
            SyncStatus::Failed => write!(f, "failed"),
            SyncStatus::Conflict => write!(f, "conflict"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InboxOperation {
    pub id: EntityId,
    pub workspace_id: EntityId,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub operation: SyncOperationType,
    pub payload: serde_json::Value,
    pub source_client_id: Option<String>,
    pub status: InboxStatus,
    pub processed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InboxStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    Conflict,
}
impl std::fmt::Display for InboxStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InboxStatus::Pending => write!(f, "pending"),
            InboxStatus::Processing => write!(f, "processing"),
            InboxStatus::Completed => write!(f, "completed"),
            InboxStatus::Failed => write!(f, "failed"),
            InboxStatus::Conflict => write!(f, "conflict"),
        }
    }
}

#[async_trait]
pub trait SyncRepositoryTrait: Send + Sync {
    // Outbox operations
    async fn create_outbox_operation(&self, operation: &SyncOperation) -> Result<()>;
    async fn get_pending_outbox(&self, workspace_id: &EntityId, limit: usize) -> Result<Vec<SyncOperation>>;
    async fn update_outbox_operation(&self, operation: &SyncOperation) -> Result<()>;
    async fn mark_outbox_completed(&self, id: &EntityId) -> Result<()>;
    async fn mark_outbox_failed(&self, id: &EntityId, error: &str) -> Result<()>;
    async fn increment_outbox_retry(&self, id: &EntityId) -> Result<()>;

    // Inbox operations
    async fn create_inbox_operation(&self, operation: &InboxOperation) -> Result<()>;
    async fn get_pending_inbox(&self, workspace_id: &EntityId, limit: usize) -> Result<Vec<InboxOperation>>;
    async fn update_inbox_operation(&self, operation: &InboxOperation) -> Result<()>;
    async fn mark_inbox_completed(&self, id: &EntityId) -> Result<()>;
    async fn mark_inbox_failed(&self, id: &EntityId) -> Result<()>;
}

pub struct SyncRepository {
    base: BaseRepository,
}

impl SyncRepository {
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
impl SyncRepositoryTrait for SyncRepository {
    async fn create_outbox_operation(&self, operation: &SyncOperation) -> Result<()> {
        let payload_json = serde_json::to_string(&operation.payload)?;

        query(
            r#"
            INSERT INTO sync_outbox (
                id, workspace_id, entity_type, entity_id, operation,
                payload, status, retry_count, last_error,
                created_at, updated_at, acknowledged_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(operation.id.to_string())
        .bind(operation.workspace_id.to_string())
        .bind(&operation.entity_type)
        .bind(operation.entity_id.to_string())
        .bind(operation.operation.to_string())
        .bind(&payload_json)
        .bind(operation.status.to_string())
        .bind(operation.retry_count)
        .bind(&operation.last_error)
        .bind(operation.created_at)
        .bind(operation.updated_at)
        .bind(operation.acknowledged_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_pending_outbox(&self, workspace_id: &EntityId, limit: usize) -> Result<Vec<SyncOperation>> {
        let rows = query_as::<_, SyncOperationRow>(
            r#"
            SELECT id, workspace_id, entity_type, entity_id, operation,
                   payload, status, retry_count, last_error,
                   created_at, updated_at, acknowledged_at
            FROM sync_outbox
            WHERE workspace_id = ? AND status IN ('pending', 'failed')
            ORDER BY retry_count ASC, created_at ASC
            LIMIT ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(limit as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect::<Vec<SyncOperation>>())
    }

    async fn update_outbox_operation(&self, operation: &SyncOperation) -> Result<()> {
        let payload_json = serde_json::to_string(&operation.payload)?;

        query(
            r#"
            UPDATE sync_outbox
            SET status = ?, retry_count = ?, last_error = ?,
                updated_at = ?, acknowledged_at = ?
            WHERE id = ?
            "#,
        )
        .bind(operation.status.to_string())
        .bind(operation.retry_count)
        .bind(&operation.last_error)
        .bind(operation.updated_at)
        .bind(operation.acknowledged_at)
        .bind(operation.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn mark_outbox_completed(&self, id: &EntityId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE sync_outbox
            SET status = 'completed', updated_at = ?, acknowledged_at = ?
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

    async fn mark_outbox_failed(&self, id: &EntityId, error: &str) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE sync_outbox
            SET status = 'failed', last_error = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(error)
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn increment_outbox_retry(&self, id: &EntityId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE sync_outbox
            SET retry_count = retry_count + 1, status = 'pending', updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn create_inbox_operation(&self, operation: &InboxOperation) -> Result<()> {
        let payload_json = serde_json::to_string(&operation.payload)?;

        query(
            r#"
            INSERT INTO sync_inbox (
                id, workspace_id, entity_type, entity_id, operation,
                payload, source_client_id, status, processed_at, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(operation.id.to_string())
        .bind(operation.workspace_id.to_string())
        .bind(&operation.entity_type)
        .bind(operation.entity_id.to_string())
        .bind(operation.operation.to_string())
        .bind(&payload_json)
        .bind(&operation.source_client_id)
        .bind(operation.status.to_string())
        .bind(operation.processed_at)
        .bind(operation.created_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_pending_inbox(&self, workspace_id: &EntityId, limit: usize) -> Result<Vec<InboxOperation>> {
        let rows = query_as::<_, InboxOperationRow>(
            r#"
            SELECT id, workspace_id, entity_type, entity_id, operation,
                   payload, source_client_id, status, processed_at, created_at
            FROM sync_inbox
            WHERE workspace_id = ? AND status = 'pending'
            ORDER BY created_at ASC
            LIMIT ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(limit as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect::<Vec<InboxOperation>>())
    }

    async fn update_inbox_operation(&self, operation: &InboxOperation) -> Result<()> {
        let payload_json = serde_json::to_string(&operation.payload)?;

        query(
            r#"
            UPDATE sync_inbox
            SET status = ?, processed_at = ?
            WHERE id = ?
            "#,
        )
        .bind(operation.status.to_string())
        .bind(operation.processed_at)
        .bind(operation.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn mark_inbox_completed(&self, id: &EntityId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE sync_inbox
            SET status = 'completed', processed_at = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn mark_inbox_failed(&self, id: &EntityId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE sync_inbox
            SET status = 'failed', processed_at = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

#[derive(FromRow)]
struct SyncOperationRow {
    id: String,
    workspace_id: String,
    entity_type: String,
    entity_id: String,
    operation: String,
    payload: String,
    status: String,
    retry_count: u32,
    last_error: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    acknowledged_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<SyncOperationRow> for SyncOperation {
    fn from(row: SyncOperationRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse(&row.workspace_id).unwrap(),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse(&row.entity_id).unwrap(),
            operation: match row.operation.as_str() {
                "create" => SyncOperationType::Create,
                "update" => SyncOperationType::Update,
                "delete" => SyncOperationType::Delete,
                _ => SyncOperationType::Create,
            },
            payload: serde_json::from_str(&row.payload).unwrap_or_default(),
            status: match row.status.as_str() {
                "pending" => SyncStatus::Pending,
                "in_progress" => SyncStatus::InProgress,
                "completed" => SyncStatus::Completed,
                "failed" => SyncStatus::Failed,
                "conflict" => SyncStatus::Conflict,
                _ => SyncStatus::Pending,
            },
            retry_count: row.retry_count,
            last_error: row.last_error,
            created_at: row.created_at,
            updated_at: row.updated_at,
            acknowledged_at: row.acknowledged_at,
        }
    }
}

#[derive(FromRow)]
struct InboxOperationRow {
    id: String,
    workspace_id: String,
    entity_type: String,
    entity_id: String,
    operation: String,
    payload: String,
    source_client_id: Option<String>,
    status: String,
    processed_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<InboxOperationRow> for InboxOperation {
    fn from(row: InboxOperationRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse(&row.workspace_id).unwrap(),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse(&row.entity_id).unwrap(),
            operation: match row.operation.as_str() {
                "create" => SyncOperationType::Create,
                "update" => SyncOperationType::Update,
                "delete" => SyncOperationType::Delete,
                _ => SyncOperationType::Create,
            },
            payload: serde_json::from_str(&row.payload).unwrap_or_default(),
            source_client_id: row.source_client_id,
            status: match row.status.as_str() {
                "pending" => InboxStatus::Pending,
                "processing" => InboxStatus::Processing,
                "completed" => InboxStatus::Completed,
                "failed" => InboxStatus::Failed,
                "conflict" => InboxStatus::Conflict,
                _ => InboxStatus::Pending,
            },
            processed_at: row.processed_at,
            created_at: row.created_at,
        }
    }
}