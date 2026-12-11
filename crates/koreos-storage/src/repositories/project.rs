//! Project Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, ProjectId, WorkspaceId};
use koreos_domain::project::{Project, ProjectPriority, ProjectStatus};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait ProjectRepositoryTrait: Send + Sync {
    async fn create(&self, project: &Project) -> Result<()>;
    async fn get(&self, id: &ProjectId) -> Result<Option<Project>>;
    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Project>>;
    async fn update(&self, project: &Project) -> Result<()>;
    async fn delete(&self, id: &ProjectId) -> Result<()>;
    async fn get_by_owner(&self, owner_id: &EntityId) -> Result<Vec<Project>>;
}

pub struct ProjectRepository {
    base: BaseRepository,
}

impl ProjectRepository {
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
impl ProjectRepositoryTrait for ProjectRepository {
    async fn create(&self, project: &Project) -> Result<()> {
        let custom_fields_json = serde_json::to_string(&project.custom_fields)?;
        let metadata_json = serde_json::to_string(&project.metadata)?;
        let tags_json = serde_json::to_string(&project.tags)?;

        query(
            r#"
            INSERT INTO projects (
                id, workspace_id, name, description, status, priority,
                owner_id, start_date, due_date, completed_at,
                tags, custom_fields, metadata, color, icon,
                is_archived, position, created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(project.id.to_string())
        .bind(project.workspace_id.to_string())
        .bind(&project.name)
        .bind(&project.description)
        .bind(project.status.to_string())
        .bind(project.priority.to_string())
        .bind(project.owner_id.to_string())
        .bind(project.start_date)
        .bind(project.due_date)
        .bind(project.completed_at)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&project.color)
        .bind(&project.icon)
        .bind(project.is_archived)
        .bind(project.position)
        .bind(project.created_at)
        .bind(project.updated_at)
        .bind(project.deleted_at)
        .bind(project.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &ProjectId) -> Result<Option<Project>> {
        let row = query_as::<_, ProjectRow>(
            r#"
            SELECT id, workspace_id, name, description, status, priority,
                   owner_id, start_date, due_date, completed_at,
                   tags, custom_fields, metadata, color, icon,
                   is_archived, position, created_at, updated_at, deleted_at, version
            FROM projects
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, workspace_id: &WorkspaceId) -> Result<Vec<Project>> {
        let rows = query_as::<_, ProjectRow>(
            r#"
            SELECT id, workspace_id, name, description, status, priority,
                   owner_id, start_date, due_date, completed_at,
                   tags, custom_fields, metadata, color, icon,
                   is_archived, position, created_at, updated_at, deleted_at, version
            FROM projects
            WHERE workspace_id = ? AND deleted_at IS NULL
            ORDER BY position ASC, updated_at DESC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, project: &Project) -> Result<()> {
        let custom_fields_json = serde_json::to_string(&project.custom_fields)?;
        let metadata_json = serde_json::to_string(&project.metadata)?;
        let tags_json = serde_json::to_string(&project.tags)?;

        query(
            r#"
            UPDATE projects
            SET name = ?, description = ?, status = ?, priority = ?,
                start_date = ?, due_date = ?, completed_at = ?,
                tags = ?, custom_fields = ?, metadata = ?,
                color = ?, icon = ?, is_archived = ?, position = ?,
                updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&project.name)
        .bind(&project.description)
        .bind(project.status.to_string())
        .bind(project.priority.to_string())
        .bind(project.start_date)
        .bind(project.due_date)
        .bind(project.completed_at)
        .bind(&tags_json)
        .bind(&custom_fields_json)
        .bind(&metadata_json)
        .bind(&project.color)
        .bind(&project.icon)
        .bind(project.is_archived)
        .bind(project.position)
        .bind(project.updated_at)
        .bind(project.version as i64)
        .bind(project.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &ProjectId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE projects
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

    async fn get_by_owner(&self, owner_id: &EntityId) -> Result<Vec<Project>> {
        let rows = query_as::<_, ProjectRow>(
            r#"
            SELECT id, workspace_id, name, description, status, priority,
                   owner_id, start_date, due_date, completed_at,
                   tags, custom_fields, metadata, color, icon,
                   is_archived, position, created_at, updated_at, deleted_at, version
            FROM projects
            WHERE owner_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(owner_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}

#[derive(FromRow)]
struct ProjectRow {
    id: String,
    workspace_id: String,
    name: String,
    description: Option<String>,
    status: String,
    priority: String,
    owner_id: String,
    start_date: Option<chrono::DateTime<chrono::Utc>>,
    due_date: Option<chrono::DateTime<chrono::Utc>>,
    completed_at: Option<chrono::DateTime<chrono::Utc>>,
    tags: String,
    custom_fields: String,
    metadata: String,
    color: Option<String>,
    icon: Option<String>,
    is_archived: bool,
    position: i32,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<ProjectRow> for Project {
    fn from(row: ProjectRow) -> Self {
        Self {
            id: ProjectId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            name: row.name,
            description: row.description,
            status: match row.status.as_str() {
                "planning" => ProjectStatus::Planning,
                "active" => ProjectStatus::Active,
                "on_hold" => ProjectStatus::OnHold,
                "completed" => ProjectStatus::Completed,
                "archived" => ProjectStatus::Archived,
                _ => ProjectStatus::Planning,
            },
            priority: match row.priority.as_str() {
                "none" => ProjectPriority::None,
                "low" => ProjectPriority::Low,
                "medium" => ProjectPriority::Medium,
                "high" => ProjectPriority::High,
                "critical" => ProjectPriority::Critical,
                _ => ProjectPriority::Medium,
            },
            owner_id: koreos_common::id::EntityId::parse(&row.owner_id).unwrap(),
            start_date: row.start_date,
            due_date: row.due_date,
            completed_at: row.completed_at,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            custom_fields: serde_json::from_str(&row.custom_fields).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            color: row.color,
            icon: row.icon,
            is_archived: row.is_archived,
            position: row.position,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}