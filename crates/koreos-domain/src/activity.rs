//! Activity and Audit Events

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::EntityId;
use serde::{Deserialize, Serialize};

/// Activity event - user-visible business activity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEvent {
    pub id: EntityId,
    pub workspace_id: EntityId,
    pub project_id: Option<EntityId>,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub action: ActivityAction,
    pub actor_id: EntityId,
    pub changes: HashMap<String, ActivityChange>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Activity action
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityAction {
    Created,
    Updated,
    Deleted,
    Restored,
    Archived,
    Unarchived,
    Assigned,
    Unassigned,
    StatusChanged,
    PriorityChanged,
    CommentAdded,
    CommentUpdated,
    CommentDeleted,
    Mentioned,
    TagAdded,
    TagRemoved,
    LinkAdded,
    LinkRemoved,
    AttachmentAdded,
    AttachmentRemoved,
    Moved,
    Copied,
    Published,
    Unpublished,
    Completed,
    Reopened,
    Custom,
}
impl std::fmt::Display for ActivityAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActivityAction::Created => write!(f, "created"),
            ActivityAction::Updated => write!(f, "updated"),
            ActivityAction::Deleted => write!(f, "deleted"),
            ActivityAction::Restored => write!(f, "restored"),
            ActivityAction::Archived => write!(f, "archived"),
            ActivityAction::Unarchived => write!(f, "unarchived"),
            ActivityAction::Assigned => write!(f, "assigned"),
            ActivityAction::Unassigned => write!(f, "unassigned"),
            ActivityAction::StatusChanged => write!(f, "status_changed"),
            ActivityAction::PriorityChanged => write!(f, "priority_changed"),
            ActivityAction::CommentAdded => write!(f, "comment_added"),
            ActivityAction::CommentUpdated => write!(f, "comment_updated"),
            ActivityAction::CommentDeleted => write!(f, "comment_deleted"),
            ActivityAction::Mentioned => write!(f, "mentioned"),
            ActivityAction::TagAdded => write!(f, "tag_added"),
            ActivityAction::TagRemoved => write!(f, "tag_removed"),
            ActivityAction::LinkAdded => write!(f, "link_added"),
            ActivityAction::LinkRemoved => write!(f, "link_removed"),
            ActivityAction::AttachmentAdded => write!(f, "attachment_added"),
            ActivityAction::AttachmentRemoved => write!(f, "attachment_removed"),
            ActivityAction::Moved => write!(f, "moved"),
            ActivityAction::Copied => write!(f, "copied"),
            ActivityAction::Published => write!(f, "published"),
            ActivityAction::Unpublished => write!(f, "unpublished"),
            ActivityAction::Completed => write!(f, "completed"),
            ActivityAction::Reopened => write!(f, "reopened"),
            ActivityAction::Custom => write!(f, "custom"),
        }
    }
}

/// Activity change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityChange {
    pub field: String,
    pub old_value: Option<serde_json::Value>,
    pub new_value: Option<serde_json::Value>,
}

/// Audit event - security-sensitive operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: EntityId,
    pub workspace_id: EntityId,
    pub event_type: AuditEventType,
    pub actor_id: EntityId,
    pub actor_ip: Option<String>,
    pub actor_user_agent: Option<String>,
    pub resource_type: String,
    pub resource_id: Option<EntityId>,
    pub action: String,
    pub outcome: AuditOutcome,
    pub reason: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// Audit event type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    Authentication,
    Authorization,
    DataAccess,
    DataModification,
    ConfigurationChange,
    PermissionChange,
    RoleChange,
    MemberInvited,
    MemberRemoved,
    MemberRoleChanged,
    WorkspaceCreated,
    WorkspaceDeleted,
    WorkspaceArchived,
    ProjectCreated,
    ProjectDeleted,
    TaskDeleted,
    DocumentExported,
    DataExported,
    SettingsChanged,
    IntegrationAdded,
    IntegrationRemoved,
    AgentCreated,
    AgentExecuted,
    WorkflowExecuted,
    PluginInstalled,
    PluginRemoved,
    SecurityPolicyChanged,
    ApiKeyCreated,
    ApiKeyRevoked,
    LoginSuccess,
    LoginFailure,
    MfaEnabled,
    MfaDisabled,
    PasswordChanged,
    SessionRevoked,
}
impl std::fmt::Display for AuditEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditEventType::Authentication => write!(f, "authentication"),
            AuditEventType::Authorization => write!(f, "authorization"),
            AuditEventType::DataAccess => write!(f, "data_access"),
            AuditEventType::DataModification => write!(f, "data_modification"),
            AuditEventType::ConfigurationChange => write!(f, "configuration_change"),
            AuditEventType::PermissionChange => write!(f, "permission_change"),
            AuditEventType::RoleChange => write!(f, "role_change"),
            AuditEventType::MemberInvited => write!(f, "member_invited"),
            AuditEventType::MemberRemoved => write!(f, "member_removed"),
            AuditEventType::MemberRoleChanged => write!(f, "member_role_changed"),
            AuditEventType::WorkspaceCreated => write!(f, "workspace_created"),
            AuditEventType::WorkspaceDeleted => write!(f, "workspace_deleted"),
            AuditEventType::WorkspaceArchived => write!(f, "workspace_archived"),
            AuditEventType::ProjectCreated => write!(f, "project_created"),
            AuditEventType::ProjectDeleted => write!(f, "project_deleted"),
            AuditEventType::TaskDeleted => write!(f, "task_deleted"),
            AuditEventType::DocumentExported => write!(f, "document_exported"),
            AuditEventType::DataExported => write!(f, "data_exported"),
            AuditEventType::SettingsChanged => write!(f, "settings_changed"),
            AuditEventType::IntegrationAdded => write!(f, "integration_added"),
            AuditEventType::IntegrationRemoved => write!(f, "integration_removed"),
            AuditEventType::AgentCreated => write!(f, "agent_created"),
            AuditEventType::AgentExecuted => write!(f, "agent_executed"),
            AuditEventType::WorkflowExecuted => write!(f, "workflow_executed"),
            AuditEventType::PluginInstalled => write!(f, "plugin_installed"),
            AuditEventType::PluginRemoved => write!(f, "plugin_removed"),
            AuditEventType::SecurityPolicyChanged => write!(f, "security_policy_changed"),
            AuditEventType::ApiKeyCreated => write!(f, "api_key_created"),
            AuditEventType::ApiKeyRevoked => write!(f, "api_key_revoked"),
            AuditEventType::LoginSuccess => write!(f, "login_success"),
            AuditEventType::LoginFailure => write!(f, "login_failure"),
            AuditEventType::MfaEnabled => write!(f, "mfa_enabled"),
            AuditEventType::MfaDisabled => write!(f, "mfa_disabled"),
            AuditEventType::PasswordChanged => write!(f, "password_changed"),
            AuditEventType::SessionRevoked => write!(f, "session_revoked"),
        }
    }
}

/// Audit outcome
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Success,
    Failure,
    Denied,
    Error,
}
impl std::fmt::Display for AuditOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditOutcome::Success => write!(f, "success"),
            AuditOutcome::Failure => write!(f, "failure"),
            AuditOutcome::Denied => write!(f, "denied"),
            AuditOutcome::Error => write!(f, "error"),
        }
    }
}

/// Domain event - internal application events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEvent {
    pub id: EntityId,
    pub event_type: String,
    pub aggregate_id: EntityId,
    pub aggregate_type: String,
    pub payload: serde_json::Value,
    pub metadata: HashMap<String, serde_json::Value>,
    pub causation_id: Option<EntityId>,
    pub correlation_id: Option<EntityId>,
    pub created_at: DateTime<Utc>,
}

/// Event severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventSeverity {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}