//! Activity Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId};
use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, SqlitePool};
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

        query!(
            r#"
            INSERT INTO activity_events (
                id, workspace_id, project_id, entity_type, entity_id,
                action, actor_id, changes, metadata, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            event.id.to_string(),
            event.workspace_id.to_string(),
            event.project_id.map(|id| id.to_string()),
            event.entity_type,
            event.entity_id.to_string(),
            event.action.to_string(),
            event.actor_id.to_string(),
            changes_json,
            metadata_json,
            event.created_at,
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_activity(&self, id: &EntityId) -> Result<Option<ActivityEvent>> {
        let row = query_as!(
            ActivityEventRow,
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE id = ?
            "#,
            id.to_string()
        )
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_activity(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>> {
        let rows = query_as!(
            ActivityEventRow,
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE workspace_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
            workspace_id.to_string(),
            limit as i64,
            offset as i64
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn list_activity_for_entity(&self, entity_type: &str, entity_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<ActivityEvent>> {
        let rows = query_as!(
            ActivityEventRow,
            r#"
            SELECT id, workspace_id, project_id, entity_type, entity_id,
                   action, actor_id, changes, metadata, created_at
            FROM activity_events
            WHERE entity_type = ? AND entity_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
            entity_type,
            entity_id.to_string(),
            limit as i64,
            offset as i64
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn create_audit(&self, event: &AuditEvent) -> Result<()> {
        let metadata_json = serde_json::to_string(&event.metadata)?;

        query!(
            r#"
            INSERT INTO audit_events (
                id, workspace_id, event_type, actor_id, actor_ip,
                actor_user_agent, resource_type, resource_id, action,
                outcome, reason, metadata, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            event.id.to_string(),
            event.workspace_id.to_string(),
            event.event_type.to_string(),
            event.actor_id.to_string(),
            event.actor_ip,
            event.actor_user_agent,
            event.resource_type,
            event.resource_id.map(|id| id.to_string()),
            event.action,
            event.outcome.to_string(),
            event.reason,
            metadata_json,
            event.created_at,
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_audit(&self, id: &EntityId) -> Result<Option<AuditEvent>> {
        let row = query_as!(
            AuditEventRow,
            r#"
            SELECT id, workspace_id, event_type, actor_id, actor_ip,
                   actor_user_agent, resource_type, resource_id, action,
                   outcome, reason, metadata, created_at
            FROM audit_events
            WHERE id = ?
            "#,
            id.to_string()
        )
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_audit(&self, workspace_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<AuditEvent>> {
        let rows = query_as!(
            AuditEventRow,
            r#"
            SELECT id, workspace_id, event_type, actor_id, actor_ip,
                   actor_user_agent, resource_type, resource_id, action,
                   outcome, reason, metadata, created_at
            FROM audit_events
            WHERE workspace_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
            workspace_id.to_string(),
            limit as i64,
            offset as i64
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn create_domain(&self, event: &DomainEvent) -> Result<()> {
        let payload_json = serde_json::to_string(&event.payload)?;
        let metadata_json = serde_json::to_string(&event.metadata)?;

        query!(
            r#"
            INSERT INTO domain_events (
                id, event_type, aggregate_id, aggregate_type,
                payload, metadata, causation_id, correlation_id, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            event.id.to_string(),
            event.event_type,
            event.aggregate_id.to_string(),
            event.aggregate_type,
            payload_json,
            metadata_json,
            event.causation_id.map(|id| id.to_string()),
            event.correlation_id.map(|id| id.to_string()),
            event.created_at,
        )
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_domain(&self, id: &EntityId) -> Result<Option<DomainEvent>> {
        let row = query_as!(
            DomainEventRow,
            r#"
            SELECT id, event_type, aggregate_id, aggregate_type,
                   payload, metadata, causation_id, correlation_id, created_at
            FROM domain_events
            WHERE id = ?
            "#,
            id.to_string()
        )
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list_domain(&self, aggregate_id: &EntityId, limit: usize, offset: usize) -> Result<Vec<DomainEvent>> {
        let rows = query_as!(
            DomainEventRow,
            r#"
            SELECT id, event_type, aggregate_id, aggregate_type,
                   payload, metadata, causation_id, correlation_id, created_at
            FROM domain_events
            WHERE aggregate_id = ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
            aggregate_id.to_string(),
            limit as i64,
            offset as i64
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }
}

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
            id: koreos_common::id::EntityId::parse_str(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse_str(&row.workspace_id).unwrap(),
            project_id: row.project_id.map(|s| koreos_common::id::EntityId::parse_str(&s).unwrap()),
            entity_type: row.entity_type,
            entity_id: koreos_common::id::EntityId::parse_str(&row.entity_id).unwrap(),
            action: match row.action.as_str() {
                "created" => koreos_domain::activity::ActivityAction::Created,
                "updated" => koreos_domain::activity::ActivityAction::Updated,
                "deleted" => koreos_domain::activity::ActivityAction::Deleted,
                "restored" => koreos_domain::activity::ActivityAction::Restored,
                "archived" => koreos_domain::activity::ActivityAction::Archived,
                "unarchived" => koreos_domain::activity::ActivityAction::Unarchived,
                "assigned" => koreos_domain::activity::ActivityAction::Assigned,
                "unassigned" => koreos_domain::activity::ActivityAction::Unassigned,
                "status_changed" => koreos_domain::activity::ActivityAction::StatusChanged,
                "priority_changed" => koreos_domain::activity::ActivityAction::PriorityChanged,
                "comment_added" => koreos_domain::activity::ActivityAction::CommentAdded,
                "comment_updated" => koreos_domain::activity::ActivityAction::CommentUpdated,
                "comment_deleted" => koreos_domain::activity::ActivityAction::CommentDeleted,
                "mentioned" => koreos_domain::activity::ActivityAction::Mentioned,
                "tag_added" => koreos_domain::activity::ActivityAction::TagAdded,
                "tag_removed" => koreos_domain::activity::ActivityAction::TagRemoved,
                "link_added" => koreos_domain::activity::ActivityAction::LinkAdded,
                "link_removed" => koreos_domain::activity::ActivityAction::LinkRemoved,
                "attachment_added" => koreos_domain::activity::ActivityAction::AttachmentAdded,
                "attachment_removed" => koreos_domain::activity::ActivityAction::AttachmentRemoved,
                "moved" => koreos_domain::activity::ActivityAction::Moved,
                "copied" => koreos_domain::activity::ActivityAction::Copied,
                "published" => koreos_domain::activity::ActivityAction::Published,
                "unpublished" => koreos_domain::activity::ActivityAction::Unpublished,
                "completed" => koreos_domain::activity::ActivityAction::Completed,
                "reopened" => koreos_domain::activity::ActivityAction::Reopened,
                "custom" => koreos_domain::activity::ActivityAction::Custom,
                _ => koreos_domain::activity::ActivityAction::Custom,
            },
            actor_id: koreos_common::id::EntityId::parse_str(&row.actor_id).unwrap(),
            changes: serde_json::from_str(&row.changes).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
        }
    }
}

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
            id: koreos_common::id::EntityId::parse_str(&row.id).unwrap(),
            workspace_id: koreos_common::id::EntityId::parse_str(&row.workspace_id).unwrap(),
            event_type: match row.event_type.as_str() {
                "authentication" => koreos_domain::activity::AuditEventType::Authentication,
                "authorization" => koreos_domain::activity::AuditEventType::Authorization,
                "data_access" => koreos_domain::activity::AuditEventType::DataAccess,
                "data_modification" => koreos_domain::activity::AuditEventType::DataModification,
                "configuration_change" => koreos_domain::activity::AuditEventType::ConfigurationChange,
                "permission_change" => koreos_domain::activity::AuditEventType::PermissionChange,
                "role_change" => koreos_domain::activity::AuditEventType::RoleChange,
                "member_invited" => koreos_domain::activity::AuditEventType::MemberInvited,
                "member_removed" => koreos_domain::activity::AuditEventType::MemberRemoved,
                "member_role_changed" => koreos_domain::activity::AuditEventType::MemberRoleChanged,
                "workspace_created" => koreos_domain::activity::AuditEventType::WorkspaceCreated,
                "workspace_deleted" => koreos_domain::activity::AuditEventType::WorkspaceDeleted,
                "workspace_archived" => koreos_domain::activity::AuditEventType::WorkspaceArchived,
                "project_created" => koreos_domain::activity::AuditEventType::ProjectCreated,
                "project_deleted" => koreos_domain::activity::AuditEventType::ProjectDeleted,
                "task_deleted" => koreos_domain::activity::AuditEventType::TaskDeleted,
                "document_exported" => koreos_domain::activity::AuditEventType::DocumentExported,
                "data_exported" => koreos_domain::activity::AuditEventType::DataExported,
                "settings_changed" => koreos_domain::activity::AuditEventType::SettingsChanged,
                "integration_added" => koreos_domain::activity::AuditEventType::IntegrationAdded,
                "integration_removed" => koreos_domain::activity::AuditEventType::IntegrationRemoved,
                "agent_created" => koreos_domain::activity::AuditEventType::AgentCreated,
                "agent_executed" => koreos_domain::activity::AuditEventType::AgentExecuted,
                "workflow_executed" => koreos_domain::activity::AuditEventType::WorkflowExecuted,
                "plugin_installed" => koreos_domain::activity::AuditEventType::PluginInstalled,
                "plugin_removed" => koreos_domain::activity::AuditEventType::PluginRemoved,
                "security_policy_changed" => koreos_domain::activity::AuditEventType::SecurityPolicyChanged,
                "api_key_created" => koreos_domain::activity::AuditEventType::ApiKeyCreated,
                "api_key_revoked" => koreos_domain::activity::AuditEventType::ApiKeyRevoked,
                "login_success" => koreos_domain::activity::AuditEventType::LoginSuccess,
                "login_failure" => koreos_domain::activity::AuditEventType::LoginFailure,
                "mfa_enabled" => koreos_domain::activity::AuditEventType::MfaEnabled,
                "mfa_disabled" => koreos_domain::activity::AuditEventType::MfaDisabled,
                "password_changed" => koreos_domain::activity::AuditEventType::PasswordChanged,
                "session_revoked" => koreos_domain::activity::AuditEventType::SessionRevoked,
                _ => koreos_domain::activity::AuditEventType::DataAccess,
            },
            actor_id: koreos_common::id::EntityId::parse_str(&row.actor_id).unwrap(),
            actor_ip: row.actor_ip,
            actor_user_agent: row.actor_user_agent,
            resource_type: row.resource_type,
            resource_id: row.resource_id.map(|s| koreos_common::id::EntityId::parse_str(&s).unwrap()),
            action: row.action,
            outcome: match row.outcome.as_str() {
                "success" => koreos_domain::activity::AuditOutcome::Success,
                "failure" => koreos_domain::activity::AuditOutcome::Failure,
                "denied" => koreos_domain::activity::AuditOutcome::Denied,
                "error" => koreos_domain::activity::AuditOutcome::Error,
                _ => koreos_domain::activity::AuditOutcome::Error,
            },
            reason: row.reason,
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            created_at: row.created_at,
        }
    }
}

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
            id: koreos_common::id::EntityId::parse_str(&row.id).unwrap(),
            event_type: row.event_type,
            aggregate_id: koreos_common::id::EntityId::parse_str(&row.aggregate_id).unwrap(),
            aggregate_type: row.aggregate_type,
            payload: serde_json::from_str(&row.payload).unwrap_or_default(),
            metadata: serde_json::from_str(&row.metadata).unwrap_or_default(),
            causation_id: row.causation_id.map(|s| koreos_common::id::EntityId::parse_str(&s).unwrap()),
            correlation_id: row.correlation_id.map(|s| koreos_common::id::EntityId::parse_str(&s).unwrap()),
            created_at: row.created_at,
        }
    }
}