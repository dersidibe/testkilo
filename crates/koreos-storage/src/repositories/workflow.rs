//! Workflow Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, WorkflowExecutionId, WorkflowId, WorkspaceId};
use koreos_domain::workflow::{Workflow, WorkflowExecution, WorkflowExecutionStatus, WorkflowTrigger};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait WorkflowRepositoryTrait: Send + Sync {
    async fn create(&self, workflow: &Workflow) -> Result<()>;
    async fn get(&self, id: &WorkflowId) -> Result<Option<Workflow>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Workflow>>;
    async fn update(&self, workflow: &Workflow) -> Result<()>;
    async fn delete(&self, id: &WorkflowId) -> Result<()>;

    async fn create_execution(&self, execution: &WorkflowExecution) -> Result<()>;
    async fn get_execution(&self, id: &WorkflowExecutionId) -> Result<Option<WorkflowExecution>>;
    async fn list_executions(&self, workflow_id: &WorkflowId) -> Result<Vec<WorkflowExecution>>;
    async fn update_execution(&self, execution: &WorkflowExecution) -> Result<()>;
}

pub struct WorkflowRepository {
    base: BaseRepository,
}

impl WorkflowRepository {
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
impl WorkflowRepositoryTrait for WorkflowRepository {
    async fn create(&self, workflow: &Workflow) -> Result<()> {
        let trigger_json = serde_json::to_string(&workflow.trigger)?;
        let nodes_json = serde_json::to_string(&workflow.nodes)?;
        let edges_json = serde_json::to_string(&workflow.edges)?;
        let variables_json = serde_json::to_string(&workflow.variables)?;
        let config_json = serde_json::to_string(&workflow.configuration)?;
        let permissions_json = serde_json::to_string(&workflow.permissions)?;
        let tags_json = serde_json::to_string(&workflow.tags)?;

        query(
            r#"
            INSERT INTO workflows (
                id, workspace_id, name, description, trigger,
                nodes, edges, variables, configuration, permissions,
                is_enabled, version, tags, created_by,
                created_at, updated_at, deleted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(workflow.id.to_string())
        .bind(workflow.workspace_id.to_string())
        .bind(&workflow.name)
        .bind(&workflow.description)
        .bind(&trigger_json)
        .bind(&nodes_json)
        .bind(&edges_json)
        .bind(&variables_json)
        .bind(&config_json)
        .bind(&permissions_json)
        .bind(workflow.is_enabled)
        .bind(workflow.version as i64)
        .bind(&tags_json)
        .bind(workflow.created_by.to_string())
        .bind(workflow.created_at)
        .bind(workflow.updated_at)
        .bind(workflow.deleted_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &WorkflowId) -> Result<Option<Workflow>> {
        let row = query_as::<_, WorkflowRow>(
            r#"
            SELECT id, workspace_id, name, description, trigger,
                   nodes, edges, variables, configuration, permissions,
                   is_enabled, version, tags, created_by,
                   created_at, updated_at, deleted_at
            FROM workflows
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Workflow>> {
        let rows = query_as::<_, WorkflowRow>(
            r#"
            SELECT id, workspace_id, name, description, trigger,
                   nodes, edges, variables, configuration, permissions,
                   is_enabled, version, tags, created_by,
                   created_at, updated_at, deleted_at
            FROM workflows
            WHERE workspace_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, workflow: &Workflow) -> Result<()> {
        let trigger_json = serde_json::to_string(&workflow.trigger)?;
        let nodes_json = serde_json::to_string(&workflow.nodes)?;
        let edges_json = serde_json::to_string(&workflow.edges)?;
        let variables_json = serde_json::to_string(&workflow.variables)?;
        let config_json = serde_json::to_string(&workflow.configuration)?;
        let permissions_json = serde_json::to_string(&workflow.permissions)?;
        let tags_json = serde_json::to_string(&workflow.tags)?;

        query(
            r#"
            UPDATE workflows
            SET name = ?, description = ?, trigger = ?,
                nodes = ?, edges = ?, variables = ?,
                configuration = ?, permissions = ?,
                is_enabled = ?, version = ?, tags = ?,
                updated_at = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&workflow.name)
        .bind(&workflow.description)
        .bind(&trigger_json)
        .bind(&nodes_json)
        .bind(&edges_json)
        .bind(&variables_json)
        .bind(&config_json)
        .bind(&permissions_json)
        .bind(workflow.is_enabled)
        .bind(workflow.version as i64)
        .bind(&tags_json)
        .bind(workflow.updated_at)
        .bind(workflow.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &WorkflowId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE workflows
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

    async fn create_execution(&self, execution: &WorkflowExecution) -> Result<()> {
        let trigger_json = serde_json::to_string(&execution.trigger)?;
        let input_vars_json = serde_json::to_string(&execution.input_variables)?;
        let output_vars_json = serde_json::to_string(&execution.output_variables)?;
        let current_nodes_json = serde_json::to_string(&execution.current_node_ids)?;
        let completed_nodes_json = serde_json::to_string(&execution.completed_node_ids)?;
        let failed_nodes_json = serde_json::to_string(&execution.failed_node_ids)?;
        let node_executions_json = serde_json::to_string(&execution.node_executions)?;
        let metadata_json = serde_json::to_string(&execution.metadata)?;

        query(
            r#"
            INSERT INTO workflow_executions (
                id, workflow_id, workspace_id, trigger,
                input_variables, output_variables, status,
                current_node_ids, completed_node_ids, failed_node_ids,
                node_executions, error, started_at, completed_at,
                duration_ms, metadata
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(execution.id.to_string())
        .bind(execution.workflow_id.to_string())
        .bind(execution.workspace_id.to_string())
        .bind(&trigger_json)
        .bind(&input_vars_json)
        .bind(&output_vars_json)
        .bind(execution.status.to_string())
        .bind(&current_nodes_json)
        .bind(&completed_nodes_json)
        .bind(&failed_nodes_json)
        .bind(&node_executions_json)
        .bind(&execution.error)
        .bind(execution.started_at)
        .bind(execution.completed_at)
        .bind(execution.duration_ms.map(|v| v as i64))
        .bind(&metadata_json)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_execution(&self, id: &WorkflowExecutionId) -> Result<Option<WorkflowExecution>> {
        let row = query_as::<_, WorkflowExecutionRow>(
            r#"
            SELECT id, workflow_id, workspace_id, trigger,
                   input_variables, output_variables, status,
                   current_node_ids, completed_node_ids, failed_node_ids,
                   node_executions, error, started_at, completed_at,
                   duration_ms, metadata
            FROM workflow_executions
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_executions(&self, workflow_id: &WorkflowId) -> Result<Vec<WorkflowExecution>> {
        let rows = query_as::<_, WorkflowExecutionRow>(
            r#"
            SELECT id, workflow_id, workspace_id, trigger,
                   input_variables, output_variables, status,
                   current_node_ids, completed_node_ids, failed_node_ids,
                   node_executions, error, started_at, completed_at,
                   duration_ms, metadata
            FROM workflow_executions
            WHERE workflow_id = ?
            ORDER BY started_at DESC
            "#,
        )
        .bind(workflow_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update_execution(&self, execution: &WorkflowExecution) -> Result<()> {
        let output_vars_json = serde_json::to_string(&execution.output_variables)?;
        let current_nodes_json = serde_json::to_string(&execution.current_node_ids)?;
        let completed_nodes_json = serde_json::to_string(&execution.completed_node_ids)?;
        let failed_nodes_json = serde_json::to_string(&execution.failed_node_ids)?;
        let node_executions_json = serde_json::to_string(&execution.node_executions)?;
        let metadata_json = serde_json::to_string(&execution.metadata)?;

        query(
            r#"
            UPDATE workflow_executions
            SET output_variables = ?, status = ?,
                current_node_ids = ?, completed_node_ids = ?, failed_node_ids = ?,
                node_executions = ?, error = ?, completed_at = ?,
                duration_ms = ?, metadata = ?
            WHERE id = ?
            "#,
        )
        .bind(&output_vars_json)
        .bind(execution.status.to_string())
        .bind(&current_nodes_json)
        .bind(&completed_nodes_json)
        .bind(&failed_nodes_json)
        .bind(&node_executions_json)
        .bind(&execution.error)
        .bind(execution.completed_at)
        .bind(execution.duration_ms.map(|v| v as i64))
        .bind(&metadata_json)
        .bind(execution.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

#[derive(FromRow)]
struct WorkflowRow {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    trigger: String,
    nodes: String,
    edges: String,
    variables: String,
    configuration: String,
    permissions: String,
    is_enabled: bool,
    version: u32,
    tags: String,
    created_by: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<WorkflowRow> for Workflow {
    fn from(row: WorkflowRow) -> Self {
        Self {
            id: WorkflowId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            description: row.description,
            trigger: serde_json::from_str(&row.trigger).unwrap_or(WorkflowTrigger::Manual),
            nodes: serde_json::from_str(&row.nodes).unwrap_or_default(),
            edges: serde_json::from_str(&row.edges).unwrap_or_default(),
            variables: serde_json::from_str(&row.variables).unwrap_or_default(),
            configuration: serde_json::from_str(&row.configuration).unwrap_or_default(),
            permissions: serde_json::from_str(&row.permissions).unwrap_or_default(),
            is_enabled: row.is_enabled,
            version: row.version,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            created_by: koreos_common::id::EntityId::parse(&row.created_by).unwrap(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

#[derive(FromRow)]
struct WorkflowExecutionRow {
    id: String,
    workflow_id: String,
    workspace_id: String,
    trigger: String,
    input_variables: String,
    output_variables: String,
    status: String,
    current_node_ids: String,
    completed_node_ids: String,
    failed_node_ids: String,
    node_executions: String,
    error: Option<String>,
    started_at: chrono::DateTime<chrono::Utc>,
    completed_at: Option<chrono::DateTime<chrono::Utc>>,
    duration_ms: Option<u64>,
    metadata: String,
}

impl From<WorkflowExecutionRow> for WorkflowExecution {
    fn from(row: WorkflowExecutionRow) -> Self {
        Self {
            id: WorkflowExecutionId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workflow_id: WorkflowId::from(koreos_common::id::EntityId::parse(&row.workflow_id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            trigger: serde_json::from_str(&row.trigger).unwrap_or(WorkflowTrigger::Manual),
            input_variables: serde_json::from_str(&row.input_variables).unwrap_or_default(),
            output_variables: serde_json::from_str(&row.output_variables).unwrap_or_default(),
            status: match row.status.as_str() {
                "created" => WorkflowExecutionStatus::Created,
                "validating" => WorkflowExecutionStatus::Validating,
                "running" => WorkflowExecutionStatus::Running,
                "paused" => WorkflowExecutionStatus::Paused,
                "awaiting_approval" => WorkflowExecutionStatus::AwaitingApproval,
                "completed" => WorkflowExecutionStatus::Completed,
                "failed" => WorkflowExecutionStatus::Failed,
                "cancelled" => WorkflowExecutionStatus::Cancelled,
                "timed_out" => WorkflowExecutionStatus::TimedOut,
                _ => WorkflowExecutionStatus::Created,
            },
            current_node_ids: serde_json::from_str(&row.current_node_ids).unwrap_or_default(),
            completed_node_ids: serde_json::from_str(&row.completed_node_ids).unwrap_or_default(),
            failed_node_ids: serde_json::from_str(&row.failed_node_ids).unwrap_or_default(),
            node_executions: serde_json::from_str(&row.node_executions).unwrap_or_default(),
            error: row.error,
            started_at: row.started_at,
            completed_at: row.completed_at,
            duration_ms: row.duration_ms,
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
        }
    }
}