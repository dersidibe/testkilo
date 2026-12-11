//! Task Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, ProjectId, TaskId, WorkspaceId};
use koreos_domain::task::{Task, TaskPriority, TaskStatus};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait TaskRepositoryTrait: Send + Sync {
    async fn create(&self, task: &Task) -> Result<()>;
    async fn get(&self, id: &TaskId) -> Result<Option<Task>>;
    async fn list(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<Vec<Task>>;
    async fn update(&self, task: &Task) -> Result<()>;
    async fn delete(&self, id: &TaskId) -> Result<()>;
    async fn get_by_assignee(&self, assignee_id: &EntityId) -> Result<Vec<Task>>;
    async fn get_by_reporter(&self, reporter_id: &EntityId) -> Result<Vec<Task>>;
}

pub struct TaskRepository {
    base: BaseRepository,
}

impl TaskRepository {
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
impl TaskRepositoryTrait for TaskRepository {
    async fn create(&self, task: &Task) -> Result<()> {
        let tags_json = serde_json::to_string(&task.tags)?;
        let labels_json = serde_json::to_string(&task.labels)?;
        let dependencies_json = serde_json::to_string(&task.dependencies)?;
        let checklists_json = serde_json::to_string(&task.checklists)?;
        let custom_fields_json = serde_json::to_string(&task.custom_fields)?;
        let metadata_json = serde_json::to_string(&task.metadata)?;

        query(
            r#"
            INSERT INTO tasks (
                id, workspace_id, project_id, parent_task_id,
                title, description, status, priority,
                assignee_id, reporter_id, due_date, start_date,
                completed_at, estimated_effort, actual_effort, time_spent,
                tags, labels, position, dependencies, checklists,
                custom_fields, metadata, is_recurring, recurrence_rule,
                recurring_parent_id, created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(task.id.to_string())
        .bind(task.workspace_id.to_string())
        .bind(task.project_id.map(|id| id.to_string()))
        .bind(task.parent_task_id.map(|id| id.to_string()))
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status.to_string())
        .bind(task.priority.to_string())
        .bind(task.assignee_id.map(|id| id.to_string()))
        .bind(task.reporter_id.to_string())
        .bind(task.due_date)
        .bind(task.start_date)
        .bind(task.completed_at)
        .bind(task.estimated_effort)
        .bind(task.actual_effort)
        .bind(task.time_spent)
        .bind(&tags_json)
        .bind(&labels_json)
        .bind(task.position)
        .bind(&dependencies_json)
        .bind(&checklists_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(task.is_recurring)
        .bind(&task.recurrence_rule)
        .bind(task.recurring_parent_id.map(|id| id.to_string()))
        .bind(task.created_at)
        .bind(task.updated_at)
        .bind(task.deleted_at)
        .bind(task.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &TaskId) -> Result<Option<Task>> {
        let row = query_as::<_, TaskRow>(
            r#"
            SELECT id, workspace_id, project_id, parent_task_id,
                   title, description, status, priority,
                   assignee_id, reporter_id, due_date, start_date,
                   completed_at, estimated_effort, actual_effort, time_spent,
                   tags, labels, position, dependencies, checklists,
                   custom_fields, metadata, is_recurring, recurrence_rule,
                   recurring_parent_id, created_at, updated_at, deleted_at, version
            FROM tasks
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<Vec<Task>> {
        let mut query_builder = sqlx::QueryBuilder::new(
            r#"
            SELECT id, workspace_id, project_id, parent_task_id,
                   title, description, status, priority,
                   assignee_id, reporter_id, due_date, start_date,
                   completed_at, estimated_effort, actual_effort, time_spent,
                   tags, labels, position, dependencies, checklists,
                   custom_fields, metadata, is_recurring, recurrence_rule,
                   recurring_parent_id, created_at, updated_at, deleted_at, version
            FROM tasks
            WHERE workspace_id = ? AND deleted_at IS NULL
            "#
        );
        query_builder.push_bind(workspace_id.to_string());

        if let Some(pid) = project_id {
            query_builder.push(" AND project_id = ");
            query_builder.push_bind(pid.to_string());
        }

        query_builder.push(" ORDER BY position ASC, updated_at DESC");

        let rows = query_builder
            .build_query_as::<TaskRow>()
            .fetch_all(self.pool())
            .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, task: &Task) -> Result<()> {
        let tags_json = serde_json::to_string(&task.tags)?;
        let labels_json = serde_json::to_string(&task.labels)?;
        let dependencies_json = serde_json::to_string(&task.dependencies)?;
        let checklists_json = serde_json::to_string(&task.checklists)?;
        let custom_fields_json = serde_json::to_string(&task.custom_fields)?;
        let metadata_json = serde_json::to_string(&task.metadata)?;

        query(
            r#"
            UPDATE tasks
            SET title = ?, description = ?, status = ?, priority = ?,
                assignee_id = ?, due_date = ?, start_date = ?,
                completed_at = ?, estimated_effort = ?, actual_effort = ?,
                time_spent = ?, tags = ?, labels = ?, position = ?,
                dependencies = ?, checklists = ?,
                custom_fields = ?, metadata = ?,
                is_recurring = ?, recurrence_rule = ?,
                updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.status.to_string())
        .bind(task.priority.to_string())
        .bind(task.assignee_id.map(|id| id.to_string()))
        .bind(task.due_date)
        .bind(task.start_date)
        .bind(task.completed_at)
        .bind(task.estimated_effort)
        .bind(task.actual_effort)
        .bind(task.time_spent)
        .bind(&tags_json)
        .bind(&labels_json)
        .bind(task.position)
        .bind(&dependencies_json)
        .bind(&checklists_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(task.is_recurring)
        .bind(&task.recurrence_rule)
        .bind(task.updated_at)
        .bind(task.version as i64)
        .bind(task.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &TaskId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE tasks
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

    async fn get_by_assignee(&self, assignee_id: &EntityId) -> Result<Vec<Task>> {
        let rows = query_as::<_, TaskRow>(
            r#"
            SELECT id, workspace_id, project_id, parent_task_id,
                   title, description, status, priority,
                   assignee_id, reporter_id, due_date, start_date,
                   completed_at, estimated_effort, actual_effort, time_spent,
                   tags, labels, position, dependencies, checklists,
                   custom_fields, metadata, is_recurring, recurrence_rule,
                   recurring_parent_id, created_at, updated_at, deleted_at, version
            FROM tasks
            WHERE assignee_id = ? AND deleted_at IS NULL
            ORDER BY due_date ASC, priority DESC, updated_at DESC
            "#,
        )
        .bind(assignee_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn get_by_reporter(&self, reporter_id: &EntityId) -> Result<Vec<Task>> {
        let rows = query_as::<_, TaskRow>(
            r#"
            SELECT id, workspace_id, project_id, parent_task_id,
                   title, description, status, priority,
                   assignee_id, reporter_id, due_date, start_date,
                   completed_at, estimated_effort, actual_effort, time_spent,
                   tags, labels, position, dependencies, checklists,
                   custom_fields, metadata, is_recurring, recurrence_rule,
                   recurring_parent_id, created_at, updated_at, deleted_at, version
            FROM tasks
            WHERE reporter_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(reporter_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}

#[derive(FromRow)]
struct TaskRow {
    id: String,
    workspace_id: String,
    project_id: Option<String>,
    parent_task_id: Option<String>,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    assignee_id: Option<String>,
    reporter_id: String,
    due_date: Option<chrono::DateTime<chrono::Utc>>,
    start_date: Option<chrono::DateTime<chrono::Utc>>,
    completed_at: Option<chrono::DateTime<chrono::Utc>>,
    estimated_effort: Option<i32>,
    actual_effort: Option<i32>,
    time_spent: i32,
    tags: String,
    labels: String,
    position: f64,
    dependencies: String,
    checklists: String,
    custom_fields: String,
    metadata: String,
    is_recurring: bool,
    recurrence_rule: Option<String>,
    recurring_parent_id: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<TaskRow> for Task {
    fn from(row: TaskRow) -> Self {
        Self {
            id: TaskId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            project_id: row.project_id.map(|s| koreos_common::id::ProjectId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            parent_task_id: row.parent_task_id.map(|s| TaskId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            title: row.title,
            description: row.description,
            status: match row.status.as_str() {
                "inbox" => TaskStatus::Inbox,
                "todo" => TaskStatus::Todo,
                "in_progress" => TaskStatus::InProgress,
                "blocked" => TaskStatus::Blocked,
                "in_review" => TaskStatus::InReview,
                "done" => TaskStatus::Done,
                "cancelled" => TaskStatus::Cancelled,
                _ => TaskStatus::Inbox,
            },
            priority: match row.priority.as_str() {
                "none" => TaskPriority::None,
                "low" => TaskPriority::Low,
                "medium" => TaskPriority::Medium,
                "high" => TaskPriority::High,
                "critical" => TaskPriority::Critical,
                _ => TaskPriority::Medium,
            },
            assignee_id: row.assignee_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            reporter_id: koreos_common::id::EntityId::parse(&row.reporter_id).unwrap(),
            due_date: row.due_date,
            start_date: row.start_date,
            completed_at: row.completed_at,
            estimated_effort: row.estimated_effort.map(|v| v as u32),
            actual_effort: row.actual_effort.map(|v| v as u32),
            time_spent: row.time_spent as u32,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            labels: serde_json::from_str(&row.labels).unwrap_or_default(),
            position: row.position,
            dependencies: serde_json::from_str(&row.dependencies).unwrap_or_default(),
            checklists: serde_json::from_str(&row.checklists).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            is_recurring: row.is_recurring,
            recurrence_rule: row.recurrence_rule,
            recurring_parent_id: row.recurring_parent_id.map(|s| TaskId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}