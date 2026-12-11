//! Workspace Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, WorkspaceId};
use koreos_domain::workspace::{Workspace, WorkspaceMember, WorkspacePermissions, WorkspaceRole, WorkspaceSettings, WorkspaceType};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::sync::Arc;

use crate::BaseRepository;

/// Workspace repository trait
#[async_trait]
pub trait WorkspaceRepositoryTrait: Send + Sync {
    async fn create(&self, workspace: &Workspace) -> Result<()>;
    async fn get(&self, id: &WorkspaceId) -> Result<Option<Workspace>>;
    async fn list(&self, user_id: &EntityId) -> Result<Vec<Workspace>>;
    async fn update(&self, workspace: &Workspace) -> Result<()>;
    async fn delete(&self, id: &WorkspaceId) -> Result<()>;
    async fn get_by_owner(&self, owner_id: &EntityId) -> Result<Vec<Workspace>>;
    
    // Member operations
    async fn add_member(&self, member: &WorkspaceMember) -> Result<()>;
    async fn get_member(&self, workspace_id: &WorkspaceId, user_id: &EntityId) -> Result<Option<WorkspaceMember>>;
    async fn list_members(&self, workspace_id: &WorkspaceId) -> Result<Vec<WorkspaceMember>>;
    async fn update_member(&self, member: &WorkspaceMember) -> Result<()>;
    async fn remove_member(&self, workspace_id: &WorkspaceId, user_id: &EntityId) -> Result<()>;
    async fn update_member_role(&self, workspace_id: &WorkspaceId, user_id: &EntityId, role: WorkspaceRole) -> Result<()>;
}

/// SQLite workspace repository implementation
pub struct WorkspaceRepository {
    base: BaseRepository,
}

impl WorkspaceRepository {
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
impl WorkspaceRepositoryTrait for WorkspaceRepository {
    async fn create(&self, workspace: &Workspace) -> Result<()> {
        let settings_json = serde_json::to_string(&workspace.settings)?;
        let metadata_json = serde_json::to_string(&workspace.metadata)?;

        query(
            r#"
            INSERT INTO workspaces (
                id, name, description, workspace_type, owner_id,
                settings, metadata, created_at, updated_at, deleted_at, version
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(workspace.id.to_string())
        .bind(&workspace.name)
        .bind(&workspace.description)
        .bind(workspace.workspace_type.to_string())
        .bind(workspace.owner_id.to_string())
        .bind(&settings_json)
        .bind(&metadata_json)
        .bind(workspace.created_at)
        .bind(workspace.updated_at)
        .bind(workspace.deleted_at)
        .bind(workspace.version as i64)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &WorkspaceId) -> Result<Option<Workspace>> {
        let row = query_as::<_, WorkspaceRow>(
            r#"
            SELECT id, name, description, workspace_type, owner_id,
                   settings, metadata, created_at, updated_at, deleted_at, version
            FROM workspaces
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self, user_id: &EntityId) -> Result<Vec<Workspace>> {
        let rows = query_as::<_, WorkspaceRow>(
            r#"
            SELECT w.id, w.name, w.description, w.workspace_type, w.owner_id,
                   w.settings, w.metadata, w.created_at, w.updated_at, w.deleted_at, w.version
            FROM workspaces w
            JOIN workspace_members wm ON w.id = wm.workspace_id
            WHERE wm.user_id = ? AND w.deleted_at IS NULL
            ORDER BY w.updated_at DESC
            "#,
        )
        .bind(user_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, workspace: &Workspace) -> Result<()> {
        let settings_json = serde_json::to_string(&workspace.settings)?;
        let metadata_json = serde_json::to_string(&workspace.metadata)?;

        query(
            r#"
            UPDATE workspaces
            SET name = ?, description = ?, workspace_type = ?,
                settings = ?, metadata = ?, updated_at = ?, version = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&workspace.name)
        .bind(&workspace.description)
        .bind(workspace.workspace_type.to_string())
        .bind(&settings_json)
        .bind(&metadata_json)
        .bind(workspace.updated_at)
        .bind(workspace.version as i64)
        .bind(workspace.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &WorkspaceId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE workspaces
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

    async fn get_by_owner(&self, owner_id: &EntityId) -> Result<Vec<Workspace>> {
        let rows = query_as::<_, WorkspaceRow>(
            r#"
            SELECT id, name, description, workspace_type, owner_id,
                   settings, metadata, created_at, updated_at, deleted_at, version
            FROM workspaces
            WHERE owner_id = ? AND deleted_at IS NULL
            ORDER BY updated_at DESC
            "#,
        )
        .bind(owner_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn add_member(&self, member: &WorkspaceMember) -> Result<()> {
        let permissions_json = serde_json::to_string(&member.permissions)?;

        query(
            r#"
            INSERT INTO workspace_members (
                id, workspace_id, user_id, role, permissions,
                joined_at, invited_by, accepted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(member.id.to_string())
        .bind(member.workspace_id.to_string())
        .bind(member.user_id.to_string())
        .bind(member.role.to_string())
        .bind(&permissions_json)
        .bind(member.joined_at)
        .bind(member.invited_by.map(|id| id.to_string()))
        .bind(member.accepted_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_member(&self, workspace_id: &WorkspaceId, user_id: &EntityId) -> Result<Option<WorkspaceMember>> {
        let row = query_as::<_, WorkspaceMemberRow>(
            r#"
            SELECT id, workspace_id, user_id, role, permissions,
                   joined_at, invited_by, accepted_at
            FROM workspace_members
            WHERE workspace_id = ? AND user_id = ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(user_id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_members(&self, workspace_id: &WorkspaceId) -> Result<Vec<WorkspaceMember>> {
        let rows = query_as::<_, WorkspaceMemberRow>(
            r#"
            SELECT id, workspace_id, user_id, role, permissions,
                   joined_at, invited_by, accepted_at
            FROM workspace_members
            WHERE workspace_id = ?
            ORDER BY joined_at ASC
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update_member(&self, member: &WorkspaceMember) -> Result<()> {
        let permissions_json = serde_json::to_string(&member.permissions)?;

        query(
            r#"
            UPDATE workspace_members
            SET role = ?, permissions = ?, accepted_at = ?
            WHERE workspace_id = ? AND user_id = ?
            "#,
        )
        .bind(member.role.to_string())
        .bind(&permissions_json)
        .bind(member.accepted_at)
        .bind(member.workspace_id.to_string())
        .bind(member.user_id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn remove_member(&self, workspace_id: &WorkspaceId, user_id: &EntityId) -> Result<()> {
        query(
            r#"
            DELETE FROM workspace_members
            WHERE workspace_id = ? AND user_id = ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(user_id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn update_member_role(&self, workspace_id: &WorkspaceId, user_id: &EntityId, role: WorkspaceRole) -> Result<()> {
        let permissions_json = serde_json::to_string(&WorkspacePermissions::default())?;

        query(
            r#"
            UPDATE workspace_members
            SET role = ?, permissions = ?
            WHERE workspace_id = ? AND user_id = ?
            "#,
        )
        .bind(role.to_string())
        .bind(&permissions_json)
        .bind(workspace_id.to_string())
        .bind(user_id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

// Helper structs for database mapping
#[derive(FromRow)]
struct WorkspaceRow {
    id: String,
    name: String,
    description: Option<String>,
    workspace_type: String,
    owner_id: String,
    settings: String,
    metadata: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    version: i64,
}

impl From<WorkspaceRow> for Workspace {
    fn from(row: WorkspaceRow) -> Self {
        Self {
            id: WorkspaceId::from(EntityId::parse(&row.id).unwrap()),
            name: row.name,
            description: row.description,
            workspace_type: match row.workspace_type.as_str() {
                "personal" => WorkspaceType::Personal,
                "team" => WorkspaceType::Team,
                "organization" => WorkspaceType::Organization,
                _ => WorkspaceType::Personal,
            },
            owner_id: EntityId::parse(&row.owner_id).unwrap(),
            settings: serde_json::from_str(&row.settings).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            version: row.version as u64,
        }
    }
}

#[derive(FromRow)]
struct WorkspaceMemberRow {
    id: String,
    workspace_id: String,
    user_id: String,
    role: String,
    permissions: String,
    joined_at: chrono::DateTime<chrono::Utc>,
    invited_by: Option<String>,
    accepted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<WorkspaceMemberRow> for WorkspaceMember {
    fn from(row: WorkspaceMemberRow) -> Self {
        Self {
            id: EntityId::parse(&row.id).unwrap(),
            workspace_id: WorkspaceId::from(EntityId::parse(&row.workspace_id).unwrap()),
            user_id: EntityId::parse(&row.user_id).unwrap(),
            role: match row.role.as_str() {
                "owner" => WorkspaceRole::Owner,
                "admin" => WorkspaceRole::Admin,
                "member" => WorkspaceRole::Member,
                "viewer" => WorkspaceRole::Viewer,
                _ => WorkspaceRole::Member,
            },
            permissions: serde_json::from_str(&row.permissions).unwrap_or_default(),
            joined_at: row.joined_at,
            invited_by: row.invited_by.map(|s| EntityId::parse(&s).unwrap()),
            accepted_at: row.accepted_at,
        }
    }
}