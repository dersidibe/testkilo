//! Integration Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, IntegrationId, WorkspaceId};
use koreos_domain::integration::{Integration, IntegrationAuth, IntegrationCapability, IntegrationCategory, IntegrationConfig, IntegrationStatus, IntegrationType};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait IntegrationRepositoryTrait: Send + Sync {
    async fn create(&self, integration: &Integration) -> Result<()>;
    async fn get(&self, id: &IntegrationId) -> Result<Option<Integration>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Integration>>;
    async fn update(&self, integration: &Integration) -> Result<()>;
    async fn delete(&self, id: &IntegrationId) -> Result<()>;
}

pub struct IntegrationRepository {
    base: BaseRepository,
}

impl IntegrationRepository {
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
impl IntegrationRepositoryTrait for IntegrationRepository {
    async fn create(&self, integration: &Integration) -> Result<()> {
        let config_json = serde_json::to_string(&integration.config)?;
        let auth_json = serde_json::to_string(&integration.auth)?;
        let capabilities_json = serde_json::to_string(&integration.capabilities)?;
        let tags_json = serde_json::to_string(&integration.tags)?;
        let custom_fields_json = serde_json::to_string(&integration.custom_fields)?;

        query(
            r#"
            INSERT INTO integrations (
                id, workspace_id, name, description, provider, category,
                integration_type, config, auth, capabilities, status,
                is_enabled, last_sync_at, last_error, tags, custom_fields,
                created_by, created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(integration.id.to_string())
        .bind(integration.workspace_id.to_string())
        .bind(&integration.name)
        .bind(&integration.description)
        .bind(&integration.provider)
        .bind(integration.category.to_string())
        .bind(integration.integration_type.to_string())
        .bind(&config_json)
        .bind(&auth_json)
        .bind(&capabilities_json)
        .bind(integration.status.to_string())
        .bind(integration.is_enabled)
        .bind(integration.last_sync_at)
        .bind(&integration.last_error)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(integration.created_by.to_string())
        .bind(integration.created_at)
        .bind(integration.updated_at)
        .bind(integration.deleted_at)
        .bind(integration.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &IntegrationId) -> Result<Option<Integration>> {
        let row = query_as::<_, IntegrationRow>(
            r#"
            SELECT id, workspace_id, name, description, provider, category,
                   integration_type, config, auth, capabilities, status,
                   is_enabled, last_sync_at, last_error, tags, custom_fields,
                   created_by, created_at, updated_at, deleted_at, version
            FROM integrations
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Integration>> {
        let rows = query_as::<_, IntegrationRow>(
            r#"
            SELECT id, workspace_id, name, description, provider, category,
                   integration_type, config, auth, capabilities, status,
                   is_enabled, last_sync_at, last_error, tags, custom_fields,
                   created_by, created_at, updated_at, deleted_at, version
            FROM integrations
            WHERE workspace_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, integration: &Integration) -> Result<()> {
        let config_json = serde_json::to_string(&integration.config)?;
        let auth_json = serde_json::to_string(&integration.auth)?;
        let capabilities_json = serde_json::to_string(&integration.capabilities)?;
        let tags_json = serde_json::to_string(&integration.tags)?;
        let custom_fields_json = serde_json::to_string(&integration.custom_fields)?;

        query(
            r#"
            UPDATE integrations
            SET name = ?, description = ?, provider = ?, category = ?,
                integration_type = ?, config = ?, auth = ?, capabilities = ?,
                status = ?, is_enabled = ?, last_sync_at = ?, last_error = ?,
                tags = ?, custom_fields = ?,
                updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&integration.name)
        .bind(&integration.description)
        .bind(&integration.provider)
        .bind(integration.category.to_string())
        .bind(integration.integration_type.to_string())
        .bind(&config_json)
        .bind(&auth_json)
        .bind(&capabilities_json)
        .bind(integration.status.to_string())
        .bind(integration.is_enabled)
        .bind(integration.last_sync_at)
        .bind(&integration.last_error)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(integration.updated_at)
        .bind(integration.version as i64)
        .bind(integration.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &IntegrationId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE integrations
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
}

#[derive(FromRow)]
struct IntegrationRow {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    provider: String,
    category: String,
    integration_type: String,
    config: String,
    auth: String,
    capabilities: String,
    status: String,
    is_enabled: bool,
    last_sync_at: Option<chrono::DateTime<chrono::Utc>>,
    last_error: Option<String>,
    tags: String,
    custom_fields: String,
    created_by: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<IntegrationRow> for Integration {
    fn from(row: IntegrationRow) -> Self {
        Self {
            id: IntegrationId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            description: row.description,
            provider: row.provider,
            category: match row.category.as_str() {
                "version_control" => IntegrationCategory::VersionControl,
                "communication" => IntegrationCategory::Communication,
                "project_management" => IntegrationCategory::ProjectManagement,
                "calendar" => IntegrationCategory::Calendar,
                "email" => IntegrationCategory::Email,
                "storage" => IntegrationCategory::Storage,
                "database" => IntegrationCategory::Database,
                "monitoring" => IntegrationCategory::Monitoring,
                "analytics" => IntegrationCategory::Analytics,
                "ai" => IntegrationCategory::AI,
                "custom" => IntegrationCategory::Custom,
                "other" => IntegrationCategory::Other,
                _ => IntegrationCategory::Other,
            },
            integration_type: match row.integration_type.as_str() {
                "api" => IntegrationType::Api,
                "webhook" => IntegrationType::Webhook,
                "oauth" => IntegrationType::OAuth,
                "app" => IntegrationType::App,
                "plugin" => IntegrationType::Plugin,
                "custom" => IntegrationType::Custom,
                _ => IntegrationType::Api,
            },
            config: serde_json::from_str(&row.config).unwrap_or_default(),
            auth: serde_json::from_str(&row.auth).unwrap_or(IntegrationAuth::None),
            capabilities: serde_json::from_str(&row.capabilities).unwrap_or_default(),
            status: match row.status.as_str() {
                "disconnected" => IntegrationStatus::Disconnected,
                "connecting" => IntegrationStatus::Connecting,
                "connected" => IntegrationStatus::Connected,
                "error" => IntegrationStatus::Error,
                "rate_limited" => IntegrationStatus::RateLimited,
                "disabled" => IntegrationStatus::Disabled,
                "expired" => IntegrationStatus::Expired,
                _ => IntegrationStatus::Disconnected,
            },
            is_enabled: row.is_enabled,
            last_sync_at: row.last_sync_at,
            last_error: row.last_error,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            created_by: koreos_common::id::EntityId::parse(&row.created_by).unwrap(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}