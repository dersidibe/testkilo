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

/// Audit outcome
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Success,
    Failure,
    Denied,
    Error,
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