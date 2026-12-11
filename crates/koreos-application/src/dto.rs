//! Data Transfer Objects
//!
//! DTOs for transferring data between layers and across the Tauri IPC boundary.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkspaceId, ProjectId, TaskId, KnowledgeCollectionId, KnowledgeItemId, DocumentId, AgentId, WorkflowId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

use crate::koreos_domain::{
    workspace::{WorkspaceType, WorkspaceSettings, WorkspaceRole},
    project::{ProjectStatus, ProjectPriority},
    task::{TaskStatus, TaskPriority, TaskDependency, TaskChecklist, TaskLabel},
    knowledge::{KnowledgeCollectionSettings, KnowledgeItemStatus, KnowledgeViewMode},
    document::{DocumentType, DocumentStatus},
    agent::{AgentRole, AgentExecutionMode, AgentModelConfig, AgentPermissions, AgentResourceLimits, AgentRetryPolicy},
    workflow::{WorkflowTrigger, WorkflowVariable, WorkflowConfiguration, WorkflowPermissions},
    integration::{IntegrationCategory, IntegrationType, IntegrationConfig, IntegrationAuth, IntegrationCapability},
    settings::{Theme, Language},
};

/// Workspace DTOs
#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateWorkspaceDto {
    #[validate(length(min = 1, max = 100))]
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub workspace_type: WorkspaceType,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateWorkspaceDto {
    #[validate(length(min = 1, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub settings: Option<WorkspaceSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WorkspaceDto {
    pub id: WorkspaceId,
    pub name: String,
    pub description: Option<String>,
    pub workspace_type: WorkspaceType,
    pub owner_id: EntityId,
    pub settings: WorkspaceSettings,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WorkspaceListDto {
    pub workspaces: Vec<WorkspaceDto>,
    pub active_workspace_id: Option<WorkspaceId>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct WorkspaceSwitchDto {
    pub workspace_id: WorkspaceId,
}

/// Project DTOs
#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateProjectDto {
    pub workspace_id: WorkspaceId,
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub status: Option<ProjectStatus>,
    pub priority: Option<ProjectPriority>,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateProjectDto {
    #[validate(length(min = 1, max = 200))]
    pub name: Option<String>,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub status: Option<ProjectStatus>,
    pub priority: Option<ProjectPriority>,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub tags: Option<Vec<String>>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_archived: Option<bool>,
    pub position: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectDto {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    pub description: Option<String>,
    pub status: ProjectStatus,
    pub priority: ProjectPriority,
    pub owner_id: EntityId,
    pub start_date: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_archived: bool,
    pub position: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectListDto {
    pub projects: Vec<ProjectDto>,
    pub total: u64,
}

/// Task DTOs
#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateTaskDto {
    pub workspace_id: WorkspaceId,
    pub project_id: Option<ProjectId>,
    pub parent_task_id: Option<TaskId>,
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    #[validate(length(max = 50000))]
    pub description: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub assignee_id: Option<EntityId>,
    pub due_date: Option<DateTime<Utc>>,
    pub start_date: Option<DateTime<Utc>>,
    pub estimated_effort: Option<u32>,
    pub tags: Vec<String>,
    pub labels: Vec<TaskLabel>,
    pub dependencies: Vec<TaskDependency>,
    pub checklists: Vec<TaskChecklist>,
    pub is_recurring: bool,
    pub recurrence_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateTaskDto {
    #[validate(length(min = 1, max = 500))]
    pub title: Option<String>,
    #[validate(length(max = 50000))]
    pub description: Option<String>,
    pub status: Option<TaskStatus>,
    pub priority: Option<TaskPriority>,
    pub assignee_id: Option<EntityId>,
    pub due_date: Option<DateTime<Utc>>,
    pub start_date: Option<DateTime<Utc>>,
    pub estimated_effort: Option<u32>,
    pub actual_effort: Option<u32>,
    pub tags: Option<Vec<String>>,
    pub labels: Option<Vec<TaskLabel>>,
    pub dependencies: Option<Vec<TaskDependency>>,
    pub checklists: Option<Vec<TaskChecklist>>,
    pub position: Option<f64>,
    pub custom_fields: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskDto {
    pub id: TaskId,
    pub workspace_id: WorkspaceId,
    pub project_id: Option<ProjectId>,
    pub parent_task_id: Option<TaskId>,
    pub title: String,
    pub description: Option<String>,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub assignee_id: Option<EntityId>,
    pub reporter_id: EntityId,
    pub due_date: Option<DateTime<Utc>>,
    pub start_date: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub estimated_effort: Option<u32>,
    pub actual_effort: Option<u32>,
    pub time_spent: u32,
    pub tags: Vec<String>,
    pub labels: Vec<TaskLabel>,
    pub position: f64,
    pub dependencies: Vec<TaskDependency>,
    pub checklists: Vec<TaskChecklist>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub is_recurring: bool,
    pub recurrence_rule: Option<String>,
    pub recurring_parent_id: Option<TaskId>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskListDto {
    pub tasks: Vec<TaskDto>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct BulkUpdateTasksDto {
    pub task_ids: Vec<TaskId>,
    pub updates: UpdateTaskDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TaskStatsDto {
    pub total: u64,
    pub by_status: HashMap<TaskStatus, u64>,
    pub by_priority: HashMap<TaskPriority, u64>,
    pub overdue: u64,
    pub due_today: u64,
    pub completed_today: u64,
}

/// Knowledge DTOs
#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateCollectionDto {
    pub workspace_id: WorkspaceId,
    pub parent_id: Option<KnowledgeCollectionId>,
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub settings: Option<KnowledgeCollectionSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateCollectionDto {
    #[validate(length(min = 1, max = 200))]
    pub name: Option<String>,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub settings: Option<KnowledgeCollectionSettings>,
    pub is_archived: Option<bool>,
    pub position: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KnowledgeCollectionDto {
    pub id: KnowledgeCollectionId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<KnowledgeCollectionId>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub settings: KnowledgeCollectionSettings,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub position: i32,
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KnowledgeListDto {
    pub collections: Vec<KnowledgeCollectionDto>,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateItemDto {
    pub workspace_id: WorkspaceId,
    pub collection_id: KnowledgeCollectionId,
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    #[validate(length(max = 1000000))]
    pub content: String,
    #[validate(length(max = 1000))]
    pub excerpt: Option<String>,
    pub status: Option<KnowledgeItemStatus>,
    pub tags: Vec<String>,
    pub featured_image: Option<String>,
    pub seo: Option<crate::koreos_domain::knowledge::KnowledgeItemSeo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateItemDto {
    #[validate(length(min = 1, max = 500))]
    pub title: Option<String>,
    #[validate(length(max = 1000000))]
    pub content: Option<String>,
    #[validate(length(max = 1000))]
    pub excerpt: Option<String>,
    pub status: Option<KnowledgeItemStatus>,
    pub tags: Option<Vec<String>>,
    pub featured_image: Option<String>,
    pub seo: Option<crate::koreos_domain::knowledge::KnowledgeItemSeo>,
    pub is_pinned: Option<bool>,
    pub is_published: Option<bool>,
    pub custom_fields: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KnowledgeItemDto {
    pub id: KnowledgeItemId,
    pub workspace_id: WorkspaceId,
    pub collection_id: KnowledgeCollectionId,
    pub title: String,
    pub content: String,
    pub excerpt: Option<String>,
    pub status: KnowledgeItemStatus,
    pub tags: Vec<String>,
    pub backlinks: Vec<KnowledgeItemId>,
    pub links: Vec<KnowledgeItemId>,
    pub author_id: EntityId,
    pub last_editor_id: EntityId,
    pub published_at: Option<DateTime<Utc>>,
    pub featured_image: Option<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub seo: crate::koreos_domain::knowledge::KnowledgeItemSeo,
    pub word_count: u32,
    pub reading_time: u32,
    pub is_pinned: bool,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KnowledgeItemListDto {
    pub items: Vec<KnowledgeItemDto>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

/// Document DTOs
#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct CreateDocumentDto {
    pub workspace_id: WorkspaceId,
    pub project_id: Option<ProjectId>,
    #[validate(length(min = 1, max = 500))]
    pub title: String,
    #[validate(length(max = 1000000))]
    pub content: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub document_type: Option<DocumentType>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateDocumentDto {
    #[validate(length(min = 1, max = 500))]
    pub title: Option<String>,
    #[validate(length(max = 1000000))]
    pub content: Option<String>,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub document_type: Option<DocumentType>,
    pub status: Option<DocumentStatus>,
    pub tags: Option<Vec<String>>,
    pub settings: Option<crate::koreos_domain::document::DocumentSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentDto {
    pub id: DocumentId,
    pub workspace_id: WorkspaceId,
    pub project_id: Option<ProjectId>,
    pub title: String,
    pub content: String,
    pub description: Option<String>,
    pub document_type: DocumentType,
    pub status: DocumentStatus,
    pub author_id: EntityId,
    pub last_editor_id: EntityId,
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub metadata: crate::koreos_domain::document::DocumentMetadata,
    pub settings: crate::koreos_domain::document::DocumentSettings,
    pub version: u32,
    pub is_published: bool,
    pub published_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentListDto {
    pub documents: Vec<DocumentDto>,
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
    pub total_pages: u32,
}

/// Search DTOs
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GlobalSearchDto {
    pub query: String,
    pub results: SearchResultsDto,
    pub total: u64,
    pub took_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchResultsDto {
    pub workspaces: Vec<WorkspaceDto>,
    pub projects: Vec<ProjectDto>,
    pub tasks: Vec<TaskDto>,
    pub knowledge_items: Vec<KnowledgeItemDto>,
    pub documents: Vec<DocumentDto>,
    pub agents: Vec<AgentDto>,
    pub workflows: Vec<WorkflowDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchSuggestionDto {
    pub text: String,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub highlight: Option<String>,
}

/// Settings DTOs
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsDto {
    pub theme: Theme,
    pub language: Language,
    pub date_format: String,
    pub time_format: String,
    pub week_start: crate::koreos_domain::user::WeekStart,
    pub timezone: String,
    pub notifications: crate::koreos_domain::settings::NotificationSettings,
    pub editor: crate::koreos_domain::settings::EditorSettings,
    pub keyboard_shortcuts: bool,
    pub compact_mode: bool,
    pub auto_save: bool,
    pub sidebar_collapsed: bool,
    pub default_workspace_id: Option<WorkspaceId>,
    pub default_project_view: crate::koreos_domain::workspace::ProjectView,
    pub default_task_view: crate::koreos_domain::workspace::TaskView,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct UpdateSettingsDto {
    pub theme: Option<Theme>,
    pub language: Option<Language>,
    pub date_format: Option<String>,
    pub time_format: Option<String>,
    pub week_start: Option<crate::koreos_domain::user::WeekStart>,
    pub timezone: Option<String>,
    pub notifications: Option<crate::koreos_domain::settings::NotificationSettings>,
    pub editor: Option<crate::koreos_domain::settings::EditorSettings>,
    pub keyboard_shortcuts: Option<bool>,
    pub compact_mode: Option<bool>,
    pub auto_save: Option<bool>,
    pub sidebar_collapsed: Option<bool>,
    pub default_workspace_id: Option<WorkspaceId>,
    pub default_project_view: Option<crate::koreos_domain::workspace::ProjectView>,
    pub default_task_view: Option<crate::koreos_domain::workspace::TaskView>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExportDataDto {
    pub workspaces: Vec<WorkspaceDto>,
    pub projects: Vec<ProjectDto>,
    pub tasks: Vec<TaskDto>,
    pub knowledge_collections: Vec<KnowledgeCollectionDto>,
    pub knowledge_items: Vec<KnowledgeItemDto>,
    pub documents: Vec<DocumentDto>,
    pub agents: Vec<AgentDto>,
    pub workflows: Vec<WorkflowDto>,
    pub exported_at: DateTime<Utc>,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate, TS)]
#[ts(export)]
pub struct ImportDataDto {
    pub data: ExportDataDto,
    pub overwrite_existing: bool,
    pub skip_duplicates: bool,
}

/// Agent DTOs
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentDto {
    pub id: AgentId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    pub description: Option<String>,
    pub instructions: String,
    pub role: AgentRole,
    pub model_config: AgentModelConfig,
    pub execution_mode: AgentExecutionMode,
    pub enabled_tools: Vec<String>,
    pub permissions: AgentPermissions,
    pub resource_limits: AgentResourceLimits,
    pub timeout_seconds: u32,
    pub retry_policy: AgentRetryPolicy,
    pub is_enabled: bool,
    pub is_system: bool,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

/// Workflow DTOs
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WorkflowDto {
    pub id: WorkflowId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    pub description: Option<String>,
    pub trigger: WorkflowTrigger,
    pub nodes: Vec<crate::koreos_domain::workflow::WorkflowNode>,
    pub edges: Vec<crate::koreos_domain::workflow::WorkflowEdge>,
    pub variables: HashMap<String, WorkflowVariable>,
    pub configuration: WorkflowConfiguration,
    pub permissions: WorkflowPermissions,
    pub is_enabled: bool,
    pub version: u32,
    pub tags: Vec<String>,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

/// Health check DTO
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthCheckDto {
    pub status: String,
    pub version: String,
    pub database: String,
    pub timestamp: DateTime<Utc>,
}

/// App info DTO
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppInfoDto {
    pub name: String,
    pub version: String,
    pub build_date: String,
    pub commit_hash: String,
    pub rust_version: String,
    pub tauri_version: String,
}