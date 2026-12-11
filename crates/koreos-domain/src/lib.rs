//! KoreOS Domain Entities
//!
//! This crate contains the core domain entities, value objects,
//! and domain events for the KoreOS platform.

pub mod workspace;
pub mod project;
pub mod task;
pub mod knowledge;
pub mod document;
pub mod goal;
pub mod activity;
pub mod agent;
pub mod workflow;
pub mod integration;
pub mod plugin;
pub mod user;
pub mod settings;
pub mod tag;
pub mod comment;
pub mod attachment;

// Re-export validation from koreos-common for use in validate attributes
pub mod validation {
    pub use koreos_common::validation::*;
}

pub use workspace::{Workspace, WorkspaceType, WorkspaceSettings, WorkspaceMember, WorkspaceRole};
pub use project::{Project, ProjectStatus, ProjectPriority};
pub use task::{
    Task, TaskStatus, TaskPriority, TaskDependency, TaskComment, TaskChecklist,
    TaskChecklistItem, TaskLabel, TaskAttachment,
};
pub use knowledge::{
    KnowledgeCollection, KnowledgeItem, KnowledgeTag, KnowledgeRelation,
    KnowledgeItemVersion, KnowledgeCollectionSettings,
};
pub use document::{
    Document, DocumentVersion, DocumentMetadata, DocumentSettings,
};
pub use goal::{Goal, Milestone, GoalProgress, ProjectMilestoneRelation};
pub use activity::{ActivityEvent, AuditEvent, DomainEvent, EventSeverity};
pub use agent::{
    Agent, AgentRole, AgentExecutionMode, AgentModelConfig, AgentPermissions,
    AgentResourceLimits, AgentExecution, AgentToolInvocation, AgentApprovalRequest,
};
pub use workflow::{
    Workflow, WorkflowNode, WorkflowEdge, WorkflowTrigger, WorkflowVariable,
    WorkflowExecution, WorkflowNodeExecution, WorkflowApproval,
};
pub use integration::{
    Integration, IntegrationType, IntegrationConfig, IntegrationAuth,
    IntegrationCapability, IntegrationStatus,
};
pub use plugin::{
    Plugin, PluginManifest, PluginPermission, PluginCapability, PluginStatus,
};
pub use user::{User, UserProfile, UserPreferences, UserRole};
pub use settings::{UserSettings, WorkspaceSettings as DomainWorkspaceSettings, Theme, Language};
pub use tag::{Tag, TagCategory};
pub use comment::{Comment, CommentThread};
pub use attachment::{Attachment, AttachmentType};

/// Prelude for domain imports
pub mod prelude {
    pub use crate::workspace::{Workspace, WorkspaceType, WorkspaceSettings, WorkspaceMember, WorkspaceRole};
    pub use crate::project::{Project, ProjectStatus, ProjectPriority};
    pub use crate::task::{Task, TaskStatus, TaskPriority, TaskDependency, TaskComment, TaskChecklist, TaskChecklistItem, TaskLabel, TaskAttachment};
    pub use crate::knowledge::{KnowledgeCollection, KnowledgeItem, KnowledgeTag, KnowledgeRelation, KnowledgeItemVersion, KnowledgeCollectionSettings};
    pub use crate::document::{Document, DocumentVersion, DocumentMetadata, DocumentSettings};
    pub use crate::goal::{Goal, Milestone, GoalProgress, ProjectMilestoneRelation};
    pub use crate::activity::{ActivityEvent, AuditEvent, DomainEvent, EventSeverity};
    pub use crate::agent::{Agent, AgentRole, AgentExecutionMode, AgentModelConfig, AgentPermissions, AgentResourceLimits, AgentExecution, AgentToolInvocation, AgentApprovalRequest};
    pub use crate::workflow::{Workflow, WorkflowNode, WorkflowEdge, WorkflowTrigger, WorkflowVariable, WorkflowExecution, WorkflowNodeExecution, WorkflowApproval};
    pub use crate::integration::{Integration, IntegrationType, IntegrationConfig, IntegrationAuth, IntegrationCapability, IntegrationStatus};
    pub use crate::plugin::{Plugin, PluginManifest, PluginPermission, PluginCapability, PluginStatus};
    pub use crate::user::{User, UserProfile, UserPreferences, UserRole};
    pub use crate::settings::{UserSettings, WorkspaceSettings as DomainWorkspaceSettings, Theme, Language};
    pub use crate::tag::{Tag, TagCategory};
    pub use crate::comment::{Comment, CommentThread};
    pub use crate::attachment::{Attachment, AttachmentType};
    pub use koreos_common::{EntityId, IdGenerator, UlidGenerator, UuidGenerator, Error, Result};
    pub use koreos_common::validation::{Validatable, ValidationError, ValidationErrors, patterns};
}