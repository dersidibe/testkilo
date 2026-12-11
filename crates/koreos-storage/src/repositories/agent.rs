//! Agent Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{AgentId, EntityId, WorkspaceId};
use koreos_domain::agent::{Agent, AgentExecutionMode, AgentModelConfig, AgentPermissions, AgentResourceLimits, AgentRetryPolicy, AgentRole};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait AgentRepositoryTrait: Send + Sync {
    async fn create(&self, agent: &Agent) -> Result<()>;
    async fn get(&self, id: &AgentId) -> Result<Option<Agent>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Agent>>;
    async fn update(&self, agent: &Agent) -> Result<()>;
    async fn delete(&self, id: &AgentId) -> Result<()>;
}

pub struct AgentRepository {
    base: BaseRepository,
}

impl AgentRepository {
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
impl AgentRepositoryTrait for AgentRepository {
    async fn create(&self, agent: &Agent) -> Result<()> {
        let model_config_json = serde_json::to_string(&agent.model_config)?;
        let enabled_tools_json = serde_json::to_string(&agent.enabled_tools)?;
        let permissions_json = serde_json::to_string(&agent.permissions)?;
        let resource_limits_json = serde_json::to_string(&agent.resource_limits)?;
        let retry_policy_json = serde_json::to_string(&agent.retry_policy)?;
        let tags_json = serde_json::to_string(&agent.tags)?;
        let custom_fields_json = serde_json::to_string(&agent.custom_fields)?;

        query(
            r#"
            INSERT INTO agents (
                id, workspace_id, name, description, instructions, role,
                model_config, execution_mode, enabled_tools,
                permissions, resource_limits, timeout_seconds, retry_policy,
                is_enabled, is_system, tags, custom_fields,
                created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(agent.id.to_string())
        .bind(agent.workspace_id.to_string())
        .bind(&agent.name)
        .bind(&agent.description)
        .bind(&agent.instructions)
        .bind(agent.role.to_string())
        .bind(&model_config_json)
        .bind(agent.execution_mode.to_string())
        .bind(&enabled_tools_json)
        .bind(&permissions_json)
        .bind(&resource_limits_json)
        .bind(agent.timeout_seconds)
        .bind(&retry_policy_json)
        .bind(agent.is_enabled)
        .bind(agent.is_system)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(agent.created_at)
        .bind(agent.updated_at)
        .bind(agent.deleted_at)
        .bind(agent.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &AgentId) -> Result<Option<Agent>> {
        let row = query_as::<_, AgentRow>(
            r#"
            SELECT id, workspace_id, name, description, instructions, role,
                   model_config, execution_mode, enabled_tools,
                   permissions, resource_limits, timeout_seconds, retry_policy,
                   is_enabled, is_system, tags, custom_fields,
                   created_at, updated_at, deleted_at, version
            FROM agents
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Agent>> {
        let rows = query_as::<_, AgentRow>(
            r#"
            SELECT id, workspace_id, name, description, instructions, role,
                   model_config, execution_mode, enabled_tools,
                   permissions, resource_limits, timeout_seconds, retry_policy,
                   is_enabled, is_system, tags, custom_fields,
                   created_at, updated_at, deleted_at, version
            FROM agents
            WHERE workspace_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, agent: &Agent) -> Result<()> {
        let model_config_json = serde_json::to_string(&agent.model_config)?;
        let enabled_tools_json = serde_json::to_string(&agent.enabled_tools)?;
        let permissions_json = serde_json::to_string(&agent.permissions)?;
        let resource_limits_json = serde_json::to_string(&agent.resource_limits)?;
        let retry_policy_json = serde_json::to_string(&agent.retry_policy)?;
        let tags_json = serde_json::to_string(&agent.tags)?;
        let custom_fields_json = serde_json::to_string(&agent.custom_fields)?;

        query(
            r#"
            UPDATE agents
            SET name = ?, description = ?, instructions = ?, role = ?,
                model_config = ?, execution_mode = ?, enabled_tools = ?,
                permissions = ?, resource_limits = ?, timeout_seconds = ?,
                retry_policy = ?, is_enabled = ?, is_system = ?,
                tags = ?, custom_fields = ?,
                updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&agent.name)
        .bind(&agent.description)
        .bind(&agent.instructions)
        .bind(agent.role.to_string())
        .bind(&model_config_json)
        .bind(agent.execution_mode.to_string())
        .bind(&enabled_tools_json)
        .bind(&permissions_json)
        .bind(&resource_limits_json)
        .bind(agent.timeout_seconds)
        .bind(&retry_policy_json)
        .bind(agent.is_enabled)
        .bind(agent.is_system)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(agent.updated_at)
        .bind(agent.version as i64)
        .bind(agent.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &AgentId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE agents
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
struct AgentRow {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    instructions: String,
    role: String,
    model_config: String,
    execution_mode: String,
    enabled_tools: String,
    permissions: String,
    resource_limits: String,
    timeout_seconds: u32,
    retry_policy: String,
    is_enabled: bool,
    is_system: bool,
    tags: String,
    custom_fields: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<AgentRow> for Agent {
    fn from(row: AgentRow) -> Self {
        Self {
            id: AgentId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            description: row.description,
            instructions: row.instructions,
            role: match row.role.as_str() {
                "assistant" => AgentRole::Assistant,
                "researcher" => AgentRole::Researcher,
                "analyst" => AgentRole::Analyst,
                "writer" => AgentRole::Writer,
                "coder" => AgentRole::Coder,
                "reviewer" => AgentRole::Reviewer,
                "planner" => AgentRole::Planner,
                "executor" => AgentRole::Executor,
                "coordinator" => AgentRole::Coordinator,
                "custom" => AgentRole::Custom,
                _ => AgentRole::Assistant,
            },
            model_config: serde_json::from_str(&row.model_config).unwrap_or_default(),
            execution_mode: match row.execution_mode.as_str() {
                "local" => AgentExecutionMode::Local,
                "remote" => AgentExecutionMode::Remote,
                "hybrid" => AgentExecutionMode::Hybrid,
                _ => AgentExecutionMode::Local,
            },
            enabled_tools: serde_json::from_str(&row.enabled_tools).unwrap_or_default(),
            permissions: serde_json::from_str(&row.permissions).unwrap_or_default(),
            resource_limits: serde_json::from_str(&row.resource_limits).unwrap_or_default(),
            timeout_seconds: row.timeout_seconds,
            retry_policy: serde_json::from_str(&row.retry_policy).unwrap_or_default(),
            is_enabled: row.is_enabled,
            is_system: row.is_system,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}