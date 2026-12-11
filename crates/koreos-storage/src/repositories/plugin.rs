//! Plugin Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, PluginId, WorkspaceId};
use koreos_domain::plugin::{Plugin, PluginManifest, PluginPermission, PluginStatus};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait PluginRepositoryTrait: Send + Sync {
    async fn create(&self, plugin: &Plugin) -> Result<()>;
    async fn get(&self, id: &PluginId) -> Result<Option<Plugin>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Plugin>>;
    async fn update(&self, plugin: &Plugin) -> Result<()>;
    async fn delete(&self, id: &PluginId) -> Result<()>;
}

pub struct PluginRepository {
    base: BaseRepository,
}

impl PluginRepository {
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
impl PluginRepositoryTrait for PluginRepository {
    async fn create(&self, plugin: &Plugin) -> Result<()> {
        let manifest_json = serde_json::to_string(&plugin.manifest)?;
        let permissions_json = serde_json::to_string(&plugin.permissions)?;
        let configuration_json = serde_json::to_string(&plugin.configuration)?;

        query(
            r#"
            INSERT INTO plugins (
                id, workspace_id, manifest, status, permissions,
                configuration, installed_at, updated_at, enabled_at,
                last_error, is_enabled
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(plugin.id.to_string())
        .bind(plugin.workspace_id.to_string())
        .bind(&manifest_json)
        .bind(plugin.status.to_string())
        .bind(&permissions_json)
        .bind(&configuration_json)
        .bind(plugin.installed_at)
        .bind(plugin.updated_at)
        .bind(plugin.enabled_at)
        .bind(&plugin.last_error)
        .bind(plugin.is_enabled)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &PluginId) -> Result<Option<Plugin>> {
        let row = query_as::<_, PluginRow>(
            r#"
            SELECT id, workspace_id, manifest, status, permissions,
                   configuration, installed_at, updated_at, enabled_at,
                   last_error, is_enabled
            FROM plugins
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Plugin>> {
        let rows = query_as::<_, PluginRow>(
            r#"
            SELECT id, workspace_id, manifest, status, permissions,
                   configuration, installed_at, updated_at, enabled_at,
                   last_error, is_enabled
            FROM plugins
            WHERE workspace_id = ?
            ORDER BY installed_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, plugin: &Plugin) -> Result<()> {
        let manifest_json = serde_json::to_string(&plugin.manifest)?;
        let permissions_json = serde_json::to_string(&plugin.permissions)?;
        let configuration_json = serde_json::to_string(&plugin.configuration)?;

        query(
            r#"
            UPDATE plugins
            SET manifest = ?, status = ?, permissions = ?,
                configuration = ?, updated_at = ?, enabled_at = ?,
                last_error = ?, is_enabled = ?
            WHERE id = ?
            "#,
        )
        .bind(&manifest_json)
        .bind(plugin.status.to_string())
        .bind(&permissions_json)
        .bind(&configuration_json)
        .bind(plugin.updated_at)
        .bind(plugin.enabled_at)
        .bind(&plugin.last_error)
        .bind(plugin.is_enabled)
        .bind(plugin.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &PluginId) -> Result<()> {
        query(
            r#"
            DELETE FROM plugins
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

#[derive(FromRow)]
struct PluginRow {
    id: String,
    workspace_id: String,
    manifest: String,
    status: String,
    permissions: String,
    configuration: String,
    installed_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    enabled_at: Option<chrono::DateTime<chrono::Utc>>,
    last_error: Option<String>,
    is_enabled: bool,
}

impl From<PluginRow> for Plugin {
    fn from(row: PluginRow) -> Self {
        Self {
            id: PluginId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            manifest: serde_json::from_str(&row.manifest).unwrap(),
            status: match row.status.as_str() {
                "installed" => PluginStatus::Installed,
                "enabled" => PluginStatus::Enabled,
                "disabled" => PluginStatus::Disabled,
                "error" => PluginStatus::Error,
                "updating" => PluginStatus::Updating,
                "removing" => PluginStatus::Removing,
                "incompatible" => PluginStatus::Incompatible,
                _ => PluginStatus::Installed,
            },
            permissions: serde_json::from_str(&row.permissions).unwrap_or_default(),
            configuration: serde_json::from_str(&row.configuration).unwrap_or_default(),
            installed_at: row.installed_at,
            updated_at: row.updated_at,
            enabled_at: row.enabled_at,
            last_error: row.last_error,
            is_enabled: row.is_enabled,
        }
    }
}