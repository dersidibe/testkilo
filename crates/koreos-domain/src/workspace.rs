//! Workspace Domain Entity
//!
//! A workspace is the primary organizational boundary in KoreOS.
//! It contains projects, tasks, knowledge, documents, agents, workflows, and members.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::user::UserRole;

/// Workspace entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Workspace {
    /// Unique identifier
    pub id: WorkspaceId,

    /// Workspace name
    #[validate(length(min = 1, max = 100))]
    pub name: String,

    /// Workspace description
    #[validate(length(max = 1000))]
    pub description: Option<String>,

    /// Workspace type
    pub workspace_type: WorkspaceType,

    /// Owner user ID
    pub owner_id: EntityId,

    /// Workspace settings
    pub settings: WorkspaceSettings,

    /// Custom metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: u64,
}

impl Workspace {
    /// Create a new workspace
    pub fn new(
        name: String,
        description: Option<String>,
        workspace_type: WorkspaceType,
        owner_id: EntityId,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: WorkspaceId::new(),
            name,
            description,
            workspace_type,
            owner_id,
            settings: WorkspaceSettings::default(),
            metadata: HashMap::new(),
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }

    /// Check if workspace is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if user is owner
    pub fn is_owner(&self, user_id: &EntityId) -> bool {
        self.owner_id == *user_id
    }

    /// Update the workspace
    pub fn update(&mut self, name: Option<String>, description: Option<String>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(description) = description {
            self.description = Some(description);
        }
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Archive (soft delete) the workspace
    pub fn archive(&mut self) {
        self.deleted_at = Some(Utc::now());
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Restore an archived workspace
    pub fn restore(&mut self) {
        self.deleted_at = None;
        self.updated_at = Utc::now();
        self.version += 1;
    }
}

/// Workspace type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceType {
    /// Personal workspace for individual use
    Personal,
    /// Team workspace for collaboration
    Team,
    /// Organization workspace for company-wide use
    Organization,
}

impl Default for WorkspaceType {
    fn default() -> Self {
        WorkspaceType::Personal
    }
}

impl std::fmt::Display for WorkspaceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkspaceType::Personal => write!(f, "personal"),
            WorkspaceType::Team => write!(f, "team"),
            WorkspaceType::Organization => write!(f, "organization"),
        }
    }
}

/// Workspace settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkspaceSettings {
    /// Default project view (kanban, list, calendar)
    pub default_project_view: ProjectView,

    /// Default task view
    pub default_task_view: TaskView,

    /// Enable task dependencies
    pub enable_task_dependencies: bool,

    /// Enable task recurrence
    pub enable_task_recurrence: bool,

    /// Enable time tracking
    pub enable_time_tracking: bool,

    /// Default task priority
    pub default_task_priority: crate::task::TaskPriority,

    /// Working hours configuration
    pub working_hours: WorkingHours,

    /// Notification settings
    pub notifications: WorkspaceNotificationSettings,

    /// Theme override
    pub theme: Option<crate::settings::Theme>,

    /// Language override
    pub language: Option<crate::settings::Language>,

    /// Custom fields for tasks
    pub custom_task_fields: Vec<CustomField>,

    /// Custom fields for projects
    pub custom_project_fields: Vec<CustomField>,

    /// Retention policy for deleted items (days)
    pub retention_days: u32,

    /// Maximum file upload size (bytes)
    pub max_file_size: u64,

    /// Allowed file extensions
    pub allowed_extensions: Vec<String>,

    /// Enable AI agents
    pub enable_agents: bool,

    /// Enable workflows
    pub enable_workflows: bool,

    /// Enable integrations
    pub enable_integrations: bool,
}

impl Default for WorkspaceSettings {
    fn default() -> Self {
        Self {
            default_project_view: ProjectView::Kanban,
            default_task_view: TaskView::List,
            enable_task_dependencies: true,
            enable_task_recurrence: true,
            enable_time_tracking: false,
            default_task_priority: crate::task::TaskPriority::Medium,
            working_hours: WorkingHours::default(),
            notifications: WorkspaceNotificationSettings::default(),
            theme: None,
            language: None,
            custom_task_fields: Vec::new(),
            custom_project_fields: Vec::new(),
            retention_days: 30,
            max_file_size: 50 * 1024 * 1024, // 50 MB
            allowed_extensions: vec![
                "md".to_string(), "txt".to_string(), "json".to_string(), "yaml".to_string(), "yml".to_string(), "toml".to_string(),
                "png".to_string(), "jpg".to_string(), "jpeg".to_string(), "gif".to_string(), "webp".to_string(), "svg".to_string(),
                "pdf".to_string(), "doc".to_string(), "docx".to_string(), "xls".to_string(), "xlsx".to_string(), "csv".to_string(),
            ],
            enable_agents: true,
            enable_workflows: true,
            enable_integrations: true,
        }
    }
}

/// Project view type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectView {
    Kanban,
    List,
    Calendar,
    Timeline,
    Gantt,
}

/// Task view type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskView {
    List,
    Kanban,
    Calendar,
    Table,
}

/// Working hours configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkingHours {
    /// Timezone
    pub timezone: String,

    /// Start hour (0-23)
    #[validate(range(min = 0, max = 23))]
    pub start_hour: u8,

    /// End hour (0-23)
    #[validate(range(min = 0, max = 23))]
    pub end_hour: u8,

    /// Working days (0 = Sunday, 6 = Saturday)
    pub working_days: Vec<u8>,

    /// Break start hour
    #[validate(range(min = 0, max = 23))]
    pub break_start_hour: Option<u8>,

    /// Break end hour
    #[validate(range(min = 0, max = 23))]
    pub break_end_hour: Option<u8>,
}

impl Default for WorkingHours {
    fn default() -> Self {
        Self {
            timezone: "UTC".to_string(),
            start_hour: 9,
            end_hour: 17,
            working_days: vec![1, 2, 3, 4, 5], // Mon-Fri
            break_start_hour: Some(12),
            break_end_hour: Some(13),
        }
    }
}

/// Workspace notification settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkspaceNotificationSettings {
    /// Enable email notifications
    pub email_enabled: bool,

    /// Enable push notifications
    pub push_enabled: bool,

    /// Enable in-app notifications
    pub in_app_enabled: bool,

    /// Notify on task assignment
    pub task_assigned: bool,

    /// Notify on task updates
    pub task_updated: bool,

    /// Notify on task comments
    pub task_commented: bool,

    /// Notify on mentions
    pub mentioned: bool,

    /// Notify on project updates
    pub project_updated: bool,

    /// Notify on workflow events
    pub workflow_events: bool,

    /// Notify on agent events
    pub agent_events: bool,

    /// Daily digest
    pub daily_digest: bool,

    /// Weekly digest
    pub weekly_digest: bool,
}

impl Default for WorkspaceNotificationSettings {
    fn default() -> Self {
        Self {
            email_enabled: true,
            push_enabled: true,
            in_app_enabled: true,
            task_assigned: true,
            task_updated: true,
            task_commented: true,
            mentioned: true,
            project_updated: true,
            workflow_events: true,
            agent_events: true,
            daily_digest: false,
            weekly_digest: true,
        }
    }
}

/// Custom field definition
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CustomField {
    /// Field key (unique identifier)
    #[validate(length(min = 1, max = 50))]
    pub key: String,

    /// Field label
    #[validate(length(min = 1, max = 100))]
    pub label: String,

    /// Field type
    pub field_type: CustomFieldType,

    /// Whether the field is required
    pub required: bool,

    /// Default value
    pub default_value: Option<serde_json::Value>,

    /// Field options (for select, multi-select)
    pub options: Vec<CustomFieldOption>,

    /// Help text
    pub help_text: Option<String>,

    /// Field order
    pub order: u32,
}

/// Custom field type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomFieldType {
    Text,
    LongText,
    Number,
    Integer,
    Boolean,
    Date,
    DateTime,
    Select,
    MultiSelect,
    User,
    Users,
    Url,
    Email,
    Color,
}

/// Custom field option
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CustomFieldOption {
    /// Option value
    pub value: String,

    /// Option label
    pub label: String,

    /// Option color
    pub color: Option<String>,
}

/// Workspace member
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkspaceMember {
    /// Unique identifier
    pub id: EntityId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// User ID
    pub user_id: EntityId,

    /// Member role
    pub role: WorkspaceRole,

    /// Custom permissions
    pub permissions: WorkspacePermissions,

    /// Joined timestamp
    pub joined_at: DateTime<Utc>,

    /// Invited by user ID
    pub invited_by: Option<EntityId>,

    /// Invitation accepted timestamp
    pub accepted_at: Option<DateTime<Utc>>,
}

impl WorkspaceMember {
    /// Create a new workspace member
    pub fn new(workspace_id: WorkspaceId, user_id: EntityId, role: WorkspaceRole, invited_by: Option<EntityId>) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            user_id,
            role,
            permissions: WorkspacePermissions::for_role(role),
            joined_at: now,
            invited_by,
            accepted_at: Some(now),
        }
    }

    /// Check if member has a specific permission
    pub fn has_permission(&self, permission: WorkspacePermission) -> bool {
        self.permissions.has(permission) || self.role.has_permission(permission)
    }
}

/// Workspace role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Admin,
    Member,
    Viewer,
}

impl Default for WorkspaceRole {
    fn default() -> Self {
        WorkspaceRole::Member
    }
}

impl std::fmt::Display for WorkspaceRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkspaceRole::Owner => write!(f, "owner"),
            WorkspaceRole::Admin => write!(f, "admin"),
            WorkspaceRole::Member => write!(f, "member"),
            WorkspaceRole::Viewer => write!(f, "viewer"),
        }
    }
}

impl std::fmt::Display for ProjectView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectView::Kanban => write!(f, "kanban"),
            ProjectView::List => write!(f, "list"),
            ProjectView::Calendar => write!(f, "calendar"),
            ProjectView::Timeline => write!(f, "timeline"),
            ProjectView::Gantt => write!(f, "gantt"),
        }
    }
}

impl std::fmt::Display for TaskView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskView::List => write!(f, "list"),
            TaskView::Kanban => write!(f, "kanban"),
            TaskView::Calendar => write!(f, "calendar"),
            TaskView::Table => write!(f, "table"),
        }
    }
}

impl WorkspaceRole {
    /// Get the hierarchy level (higher = more permissions)
    pub fn level(&self) -> u8 {
        match self {
            WorkspaceRole::Owner => 100,
            WorkspaceRole::Admin => 80,
            WorkspaceRole::Member => 50,
            WorkspaceRole::Viewer => 10,
        }
    }

    /// Check if this role can manage another role
    pub fn can_manage(&self, other: WorkspaceRole) -> bool {
        self.level() > other.level()
    }

    /// Check if role has a specific permission
    pub fn has_permission(&self, permission: WorkspacePermission) -> bool {
        match permission {
            WorkspacePermission::ManageWorkspace => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::ManageMembers => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::ManageRoles => matches!(self, WorkspaceRole::Owner),
            WorkspacePermission::ManageProjects => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Member),
            WorkspacePermission::ManageTasks => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Member),
            WorkspacePermission::ManageKnowledge => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Member),
            WorkspacePermission::ManageDocuments => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Member),
            WorkspacePermission::ManageAgents => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::ManageWorkflows => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::ManageIntegrations => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::ManagePlugins => matches!(self, WorkspaceRole::Owner),
            WorkspacePermission::ViewAnalytics => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin | WorkspaceRole::Member),
            WorkspacePermission::ExportData => matches!(self, WorkspaceRole::Owner | WorkspaceRole::Admin),
            WorkspacePermission::DeleteWorkspace => matches!(self, WorkspaceRole::Owner),
        }
    }
}

/// Workspace permissions bitflags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspacePermissions(u64);

impl Default for WorkspacePermissions {
    fn default() -> Self {
        Self(0)
    }
}

impl WorkspacePermissions {
    /// Create empty permissions
    pub fn empty() -> Self {
        Self(0)
    }

    /// Create full permissions
    pub fn all() -> Self {
        Self(u64::MAX)
    }

    /// Create permissions for a role
    pub fn for_role(role: WorkspaceRole) -> Self {
        let mut perms = Self::empty();
        for perm in WorkspacePermission::all() {
            if role.has_permission(perm) {
                perms = perms.with(perm);
            }
        }
        perms
    }

    /// Add a permission
    pub fn with(mut self, permission: WorkspacePermission) -> Self {
        self.0 |= 1 << (permission as u8);
        self
    }

    /// Remove a permission
    pub fn without(mut self, permission: WorkspacePermission) -> Self {
        self.0 &= !(1 << (permission as u8));
        self
    }

    /// Check if has permission
    pub fn has(&self, permission: WorkspacePermission) -> bool {
        (self.0 & (1 << (permission as u8))) != 0
    }

    /// Get all permissions as vec
    pub fn to_vec(&self) -> Vec<WorkspacePermission> {
        WorkspacePermission::all()
            .into_iter()
            .filter(|p| self.has(*p))
            .collect()
    }
}

impl std::ops::BitOr for WorkspacePermissions {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for WorkspacePermissions {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl std::ops::BitAnd for WorkspacePermissions {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

/// Individual workspace permissions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum WorkspacePermission {
    ManageWorkspace = 0,
    ManageMembers = 1,
    ManageRoles = 2,
    ManageProjects = 3,
    ManageTasks = 4,
    ManageKnowledge = 5,
    ManageDocuments = 6,
    ManageAgents = 7,
    ManageWorkflows = 8,
    ManageIntegrations = 9,
    ManagePlugins = 10,
    ViewAnalytics = 11,
    ExportData = 12,
    DeleteWorkspace = 13,
}

impl WorkspacePermission {
    /// Get all permissions
    pub fn all() -> Vec<WorkspacePermission> {
        vec![
            WorkspacePermission::ManageWorkspace,
            WorkspacePermission::ManageMembers,
            WorkspacePermission::ManageRoles,
            WorkspacePermission::ManageProjects,
            WorkspacePermission::ManageTasks,
            WorkspacePermission::ManageKnowledge,
            WorkspacePermission::ManageDocuments,
            WorkspacePermission::ManageAgents,
            WorkspacePermission::ManageWorkflows,
            WorkspacePermission::ManageIntegrations,
            WorkspacePermission::ManagePlugins,
            WorkspacePermission::ViewAnalytics,
            WorkspacePermission::ExportData,
            WorkspacePermission::DeleteWorkspace,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_creation() {
        let workspace = Workspace::new(
            "My Workspace".to_string(),
            Some("Description".to_string()),
            WorkspaceType::Personal,
            EntityId::new_v7(),
        );
        assert!(!workspace.is_deleted());
        assert_eq!(workspace.version, 1);
    }

    #[test]
    fn test_workspace_archive_restore() {
        let mut workspace = Workspace::new(
            "Test".to_string(),
            None,
            WorkspaceType::Personal,
            EntityId::new_v7(),
        );
        workspace.archive();
        assert!(workspace.is_deleted());
        workspace.restore();
        assert!(!workspace.is_deleted());
    }

    #[test]
    fn test_workspace_role_hierarchy() {
        assert!(WorkspaceRole::Owner.can_manage(WorkspaceRole::Admin));
        assert!(WorkspaceRole::Admin.can_manage(WorkspaceRole::Member));
        assert!(!WorkspaceRole::Member.can_manage(WorkspaceRole::Admin));
    }

    #[test]
    fn test_workspace_permissions() {
        let perms = WorkspacePermissions::for_role(WorkspaceRole::Admin);
        assert!(perms.has(WorkspacePermission::ManageMembers));
        assert!(perms.has(WorkspacePermission::ManageProjects));
        assert!(!perms.has(WorkspacePermission::ManageRoles));
        assert!(!perms.has(WorkspacePermission::DeleteWorkspace));
    }

    #[test]
    fn test_workspace_member_permissions() {
        let member = WorkspaceMember::new(
            WorkspaceId::new(),
            EntityId::new_v7(),
            WorkspaceRole::Member,
            None,
        );
        assert!(member.has_permission(WorkspacePermission::ManageTasks));
        assert!(!member.has_permission(WorkspacePermission::ManageMembers));
    }
}