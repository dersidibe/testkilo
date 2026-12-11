//! Activity Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId};
use koreos_domain::activity::{ActivityAction, ActivityEvent, AuditEvent, AuditEventType, AuditOutcome, DomainEvent};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait ActivityRepositoryTrait: Send + Sync {
    async fn create_activity(&self, event: &ActivityEvent) -> Result<()>;
    async fn get_activity(&self, id: &EntityId) -> Result<Option<ActivityEvent>>;
    async fn list_activity(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>>;
    async fn list_activity_for_entity(&self, entity_type: &str, entity_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>>;

    async fn create_audit(&self, event: &AuditEvent) -> Result<()>;
    async fn get_audit(&self, id: &EntityId) -> Result<Option<AuditEvent>>;
    async fn list_audit(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<AuditEvent>>;

    async fn create_domain(&self, event: &DomainEvent) -> Result<()>;
    async fn get_domain(&self, id: &EntityId) -> Result<Option<DomainEvent>>;
    async fn list_domain(&self, aggregate_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<DomainEvent>>;
}

pub struct ActivityRepository {
    base: BaseRepository,
}

impl ActivityRepository {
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
impl ActivityRepositoryTrait for ActivityRepository {
    async fn create_activity(&self, event: &ActivityEvent) -> Result<()> {
        let changes_json = serde_json::to_string(&event.changes)?;
        let metadata_json = serde_json::to_string(&event.metadata)?;

        query(
            r#"
            INSERT INTO activity_events (
                id, workspace_id, project_id, entity_type, entity_id,
                action, actor_id, changes, metadata, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(event.id.to_string())
        .bind(event.workspace_id.to_string())
        .bind(event.project_id.map(|id| id.to_string()))
        .bind(&event.entity_type)
        .bind(event.entity_id.to_string())
        .bind(event.action.to_string())
        .bind(event.actor_id.to_string())
        .bind(&changes_json)
        .bind(&metadata_json)
        .bind(event.created_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_activity(&self, id: &EntityId) -> Result<Option<ActivityEvent>> {
        let row = query_as::<_, ActivityEventRow>(
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_activity(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>> {
        let rows = query_as::<_, ActivityEventRow>(
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE workspace_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn list_activity_for_entity(&self, entity_type: &str, entity_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>> {
        let rows = query_as::<_, ActivityEventRow>(
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE entity_type = ? AND entity_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(entity_type)
        .bind(entity_id.to_string())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn create_audit(&self, event: &AuditEvent) -> Result<()> {
        let metadata_json = serde_json::to_string(&event.metadata)?;

        query(
            r#"
            INSERT INTO audit_events (
                id, workspace_id, event_type, actor_id, actor_ip,
                actor_user_agent, resource_type, resource_id, action,
                outcome, reason, metadata, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(event.id.to_string())
        .bind(event.workspace_id.to_string())
        .bind(event.event_type.to_string())
        .bind(event.actor_id.to_string())
        .bind(&event.actor_ip)
        .bind(&event.actor_user_agent)
        .bind(&event.resource_type)
        .bind(event.resource_id.map(|id| id.to_string()))
        .bind(&event.action)
        .bind(event.outcome.to_string())
        .bind(&event.reason)
        .bind(&metadata_json)
        .bind(event.created_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_audit(&self, id: &EntityId) -> Result<Option<AuditEvent>> {
        let row = query_as::<_, AuditEventRow>(
            r#"
            SELECT id, workspace_id, event_type, actor_id, actor_ip,
                   actor_user_agent, resource_type, resource_id, action,
                   outcome, reason, metadata, created_at
            FROM audit_events
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_audit(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<AuditEvent>> {
        let rows = query_as::<_, AuditEventRow>(
            r#"
            SELECT id, workspace_id, event_type, actor_id, actor_ip,
                   actor_user_agent, resource_type, resource_id, action,
                   outcome, reason, metadata, created_at
            FROM audit_events
            WHERE workspace_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(workspace_id.to_string())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn create_domain(&self, event: &DomainEvent) -> Result<()> {
        let payload_json = serde_json::to_string(&event.payload)?;
        let metadata_json = serde_json::to_string(&event.metadata)?;

        query(
            r#"
            INSERT INTO domain_events (
                id, event_type, aggregate_id, aggregate_type,
                payload, metadata, causation_id, correlation_id, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(event.id.to_string())
        .bind(&event.event_type)
        .bind(event.aggregate_id.to_string())
        .bind(&event.aggregate_type)
        .bind(&payload_json)
        .bind(&metadata_json)
        .bind(event.causation_id.map(|id| id.to_string()))
        .bind(event.correlation_id.map(|id| id.to_string()))
        .bind(event.created_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_domain(&self, id: &EntityId) -> Result<Option<DomainEvent>> {
        let row = query_as::<_, DomainEventRow>(
            r#"
            SELECT id, event_type, aggregate_id, aggregate_type,
                   payload, metadata, causation_id, correlation_id, created_at
            FROM domain_events
            WHERE id = ?
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_domain(&self, aggregate_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<DomainEvent>> {
        let rows = query_as::<_, DomainEventRow>(
            r#"
            SELECT id, event_type, aggregate_id, aggregate_type,
                   payload, metadata, causation_id, correlation_id, created_at
            FROM domain_events
            WHERE aggregate_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(aggregate_id.to_string())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}

#[derive(FromRow)]
struct ActivityEventRow {
    id: String,
    workspace_id: String,
    project_id: Option<String>,
    entity_type: String,
    entity_id: String,
    action: String,
    actor_id: String,
    changes: String,
    metadata: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<ActivityEventRow> for ActivityEvent {
    fn from(row: ActivityEventRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse(&row.workspace_id).unwrap(),
            project_id: row.project_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse(&row.entity_id).unwrap(),
            action: match row.action.as_str() {
                "created" => ActivityAction::Created,
                "updated" => ActivityAction::Updated,
                "deleted" => ActivityAction::Deleted,
                "restored" => ActivityAction::Restored,
                "archived" => ActivityAction::Archived,
                "unarchived" => ActivityAction::Unarchived,
                "assigned" => ActivityAction::Assigned,
                "unassigned" => ActivityAction::Unassigned,
                "status_changed" => ActivityAction::StatusChanged,
                "priority_changed" => ActivityAction::PriorityChanged,
                "comment_added" => ActivityAction::CommentAdded,
                "comment_updated" => ActivityAction::CommentUpdated,
                "comment_deleted" => ActivityAction::CommentDeleted,
                "mentioned" => ActivityAction::Mentioned,
                "tag_added" => ActivityAction::TagAdded,
                "tag_removed" => ActivityAction::TagRemoved,
                "link_added" => ActivityAction::LinkAdded,
                "link_removed" => ActivityAction::LinkRemoved,
                "attachment_added" => ActivityAction::AttachmentAdded,
                "attachment_removed" => ActivityAction::AttachmentRemoved,
                "moved" => ActivityAction::Moved,
                "copied" => ActivityAction::Copied,
                "published" => ActivityAction::Published,
                "unpublished" => ActivityAction::Unpublished,
                "completed" => ActivityAction::Completed,
                "reopened" => ActivityAction::Reopened,
                "custom" => ActivityAction::Custom,
                _ => ActivityAction::Custom,
            },
            actor_id: koreos_common::id::EntityId::parse(&row.actor_id).unwrap(),
            changes: serde_json::from_str(&row.changes).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
        }
    }
}

#[derive(FromRow)]
struct AuditEventRow {
    id: String,
    workspace_id: String,
    event_type: String,
    actor_id: String,
    actor_ip: Option<String>,
    actor_user_agent: Option<String>,
    resource_type: String,
    resource_id: Option<String>,
    action: String,
    outcome: String,
    reason: Option<String>,
    metadata: String,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<AuditEventRow> for AuditEvent {
    fn from(row: AuditEventRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse(&row.workspace_id).unwrap(),
            event_type: match row.event_type.as_str() {
                "authentication" => AuditEventType::Authentication,
                "authorization" => AuditEventType::Authorization,
                "data_access" => AuditEventType::DataAccess,
                "data_modification" => AuditEventType::DataModification,
                "configuration_change" => AuditEventType::ConfigurationChange,
                "permission_change" => AuditEventType::PermissionChange,
                "role_change" => AuditEventType::RoleChange,
                "member_invited" => AuditEventType::MemberInvited,
                "member_removed" => AuditEventType::MemberRemoved,
                "member_role_changed" => AuditEventType::MemberRoleChanged,
                "workspace_created" => AuditEventType::WorkspaceCreated,
                "workspace_deleted" => AuditEventType::WorkspaceDeleted,
                "workspace_archived" => AuditEventType::WorkspaceArchived,
                "project_created" => AuditEventType::ProjectCreated,
                "project_deleted" => AuditEventType::ProjectDeleted,
                "task_deleted" => AuditEventType::TaskDeleted,
                "document_exported" => AuditEventType::DocumentExported,
                "data_exported" => AuditEventType::DataExported,
                "settings_changed" => AuditEventType::SettingsChanged,
                "integration_added" => AuditEventType::IntegrationAdded,
                "integration_removed" => AuditEventType::IntegrationRemoved,
                "agent_created" => AuditEventType::AgentCreated,
                "agent_executed" => AuditEventType::AgentExecuted,
                "workflow_executed" => AuditEventType::WorkflowExecuted,
                "plugin_installed" => AuditEventType::PluginInstalled,
                "plugin_removed" => AuditEventType::PluginRemoved,
                "security_policy_changed" => AuditEventType::SecurityPolicyChanged,
                "api_key_created" => AuditEventType::ApiKeyCreated,
                "api_key_revoked" => AuditEventType::ApiKeyRevoked,
                "login_success" => AuditEventType::LoginSuccess,
                "login_failure" => AuditEventType::LoginFailure,
                "mfa_enabled" => AuditEventType::MfaEnabled,
                "mfa_disabled" => AuditEventType::MfaDisabled,
                "password_changed" => AuditEventType::PasswordChanged,
                "session_revoked" => AuditEventType::SessionRevoked,
                _ => AuditEventType::DataAccess,
            },
            actor_id: koreos_common::id::EntityId::parse(&row.actor_id).unwrap(),
            actor_ip: row.actor_ip,
            actor_user_agent: row.actor_user_agent,
            resource_type: row.resource_type,
            resource_id: row.resource_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            action: row.action,
            outcome: match row.outcome.as_str() {
                "success" => AuditOutcome::Success,
                "failure" => AuditOutcome::Failure,
                "denied" => AuditOutcome::Denied,
                "error" => AuditOutcome::Error,
                _ => AuditOutcome::Error,
            },
            reason: row.reason,
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
        }
    }
}

#[derive(FromRow)]
struct DomainEventRow {
    id: String,
    event_type: String,
    aggregate_id: String,
    aggregate_type: String,
    payload: String,
    metadata: String,
    causation_id: Option<String>,
    correlation_id: Option<String>,
    created_at: chrono::DateTime<chrono::Utc>,
}

impl From<DomainEventRow> for DomainEvent {
    fn from(row: DomainEventRow) -> Self {
        Self {
            id: koreos_common::id::EntityId::parse(&row.id).unwrap(),
            event_type: row.event_type,
            aggregate_id: koreos_common::id::EntityId::parse(&row.aggregate_id).unwrap(),
            aggregate_type: row.aggregate_type,
            payload: serde_json::from_str(&row.payload).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            causation_id: row.causation_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            correlation_id: row.correlation_id.map(|s| koreos_common::id::EntityId::parse(&s).unwrap()),
            created_at: row.created_at,
        }
    }
}