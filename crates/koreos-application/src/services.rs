//! Application Services
//!
//! Service traits and implementations for business logic.

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, WorkspaceId, ProjectId, TaskId, KnowledgeCollectionId, KnowledgeItemId, DocumentId, AgentId, WorkflowId};
use koreos_domain::{
    workspace::{Workspace, WorkspaceType, WorkspaceSettings, WorkspaceRole},
    project::{Project, ProjectStatus, ProjectPriority},
    task::{Task, TaskStatus, TaskPriority},
    knowledge::{KnowledgeCollection, KnowledgeItem, KnowledgeItemStatus},
    document::{Document, DocumentStatus, DocumentType},
    agent::{Agent, AgentRole, AgentExecutionMode},
    workflow::{Workflow, WorkflowExecution, WorkflowExecutionStatus},
};
use crate::dto::*;

/// Workspace service trait
#[async_trait]
pub trait WorkspaceService: Send + Sync {
    async fn create_workspace(&self, dto: CreateWorkspaceDto, owner_id: EntityId) -> Result<WorkspaceDto>;
    async fn get_workspace(&self, id: &WorkspaceId) -> Result<WorkspaceDto>;
    async fn list_workspaces(&self) -> Result<WorkspaceListDto>;
    async fn update_workspace(&self, id: &WorkspaceId, dto: UpdateWorkspaceDto) -> Result<WorkspaceDto>;
    async fn delete_workspace(&self, id: &WorkspaceId) -> Result<()>;
    async fn switch_workspace(&self, dto: WorkspaceSwitchDto) -> Result<WorkspaceDto>;
}

/// Project service trait
#[async_trait]
pub trait ProjectService: Send + Sync {
    async fn create_project(&self, dto: CreateProjectDto, owner_id: EntityId) -> Result<ProjectDto>;
    async fn get_project(&self, id: &ProjectId) -> Result<ProjectDto>;
    async fn list_projects(&self, workspace_id: &WorkspaceId) -> Result<ProjectListDto>;
    async fn update_project(&self, id: &ProjectId, dto: UpdateProjectDto) -> Result<ProjectDto>;
    async fn delete_project(&self, id: &ProjectId) -> Result<()>;
}

/// Task service trait
#[async_trait]
pub trait TaskService: Send + Sync {
    async fn create_task(&self, dto: CreateTaskDto, reporter_id: EntityId) -> Result<TaskDto>;
    async fn get_task(&self, id: &TaskId) -> Result<TaskDto>;
    async fn list_tasks(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<TaskListDto>;
    async fn update_task(&self, id: &TaskId, dto: UpdateTaskDto) -> Result<TaskDto>;
    async fn delete_task(&self, id: &TaskId) -> Result<()>;
    async fn bulk_update_tasks(&self, dto: BulkUpdateTasksDto) -> Result<Vec<TaskDto>>;
    async fn get_task_stats(&self, workspace_id: &WorkspaceId) -> Result<TaskStatsDto>;
}

/// Knowledge service trait
#[async_trait]
pub trait KnowledgeService: Send + Sync {
    async fn create_collection(&self, dto: CreateCollectionDto) -> Result<KnowledgeCollectionDto>;
    async fn get_collection(&self, id: &KnowledgeCollectionId) -> Result<KnowledgeCollectionDto>;
    async fn list_collections(&self, workspace_id: &WorkspaceId) -> Result<KnowledgeListDto>;
    async fn update_collection(&self, id: &KnowledgeCollectionId, dto: UpdateCollectionDto) -> Result<KnowledgeCollectionDto>;
    async fn delete_collection(&self, id: &KnowledgeCollectionId) -> Result<()>;
    
    async fn create_item(&self, dto: CreateItemDto, author_id: EntityId) -> Result<KnowledgeItemDto>;
    async fn get_item(&self, id: &KnowledgeItemId) -> Result<KnowledgeItemDto>;
    async fn list_items(&self, workspace_id: &WorkspaceId, collection_id: Option<&KnowledgeCollectionId>) -> Result<KnowledgeItemListDto>;
    async fn update_item(&self, id: &KnowledgeItemId, dto: UpdateItemDto, editor_id: EntityId) -> Result<KnowledgeItemDto>;
    async fn delete_item(&self, id: &KnowledgeItemId) -> Result<()>;
    async fn search_items(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>) -> Result<Vec<KnowledgeItemDto>>;
}

/// Document service trait
#[async_trait]
pub trait DocumentService: Send + Sync {
    async fn create_document(&self, dto: CreateDocumentDto, author_id: EntityId) -> Result<DocumentDto>;
    async fn get_document(&self, id: &DocumentId) -> Result<DocumentDto>;
    async fn list_documents(&self, workspace_id: &WorkspaceId, project_id: Option<&ProjectId>) -> Result<DocumentListDto>;
    async fn update_document(&self, id: &DocumentId, dto: UpdateDocumentDto, editor_id: EntityId) -> Result<DocumentDto>;
    async fn delete_document(&self, id: &DocumentId) -> Result<()>;
    async fn search_documents(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>) -> Result<Vec<DocumentDto>>;
}

/// Search service trait
#[async_trait]
pub trait SearchService: Send + Sync {
    async fn global_search(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>, offset: Option<usize>) -> Result<GlobalSearchDto>;
    async fn search_suggestions(&self, workspace_id: &WorkspaceId, query: &str, limit: Option<usize>) -> Result<Vec<SearchSuggestionDto>>;
}

/// Settings service trait
#[async_trait]
pub trait SettingsService: Send + Sync {
    async fn get_settings(&self, user_id: &EntityId) -> Result<SettingsDto>;
    async fn update_settings(&self, user_id: &EntityId, dto: UpdateSettingsDto) -> Result<SettingsDto>;
    async fn export_data(&self, workspace_id: &WorkspaceId) -> Result<ExportDataDto>;
    async fn import_data(&self, workspace_id: &WorkspaceId, dto: ImportDataDto) -> Result<()>;
}

/// Agent service trait
#[async_trait]
pub trait AgentService: Send + Sync {
    async fn create_agent(&self, workspace_id: &WorkspaceId, name: String, instructions: String, role: AgentRole, created_by: EntityId) -> Result<AgentDto>;
    async fn get_agent(&self, id: &AgentId) -> Result<AgentDto>;
    async fn list_agents(&self, workspace_id: &WorkspaceId) -> Result<Vec<AgentDto>>;
    async fn update_agent(&self, id: &AgentId, dto: serde_json::Value) -> Result<AgentDto>;
    async fn delete_agent(&self, id: &AgentId) -> Result<()>;
    async fn execute_agent(&self, id: &AgentId, input: serde_json::Value, triggered_by: EntityId) -> Result<WorkflowExecution>;
}

/// Workflow service trait
#[async_trait]
pub trait WorkflowService: Send + Sync {
    async fn create_workflow(&self, workspace_id: &WorkspaceId, name: String, created_by: EntityId) -> Result<WorkflowDto>;
    async fn get_workflow(&self, id: &WorkflowId) -> Result<WorkflowDto>;
    async fn list_workflows(&self, workspace_id: &WorkspaceId) -> Result<Vec<WorkflowDto>>;
    async fn update_workflow(&self, id: &WorkflowId, dto: serde_json::Value) -> Result<WorkflowDto>;
    async fn delete_workflow(&self, id: &WorkflowId) -> Result<()>;
    async fn execute_workflow(&self, id: &WorkflowId, input: HashMap<String, serde_json::Value>, triggered_by: EntityId) -> Result<WorkflowExecution>;
}

/// Health service trait
#[async_trait]
pub trait HealthService: Send + Sync {
    async fn health_check(&self) -> Result<HealthCheckDto>;
    async fn get_app_info(&self) -> Result<AppInfoDto>;
}

/// Combined application service
#[async_trait]
pub trait ApplicationService: 
    WorkspaceService + 
    ProjectService + 
    TaskService + 
    KnowledgeService + 
    DocumentService + 
    SearchService + 
    SettingsService + 
    AgentService + 
    WorkflowService + 
    HealthService + 
    Send + Sync 
{
}

#[cfg(test)]
mod tests {
    use super::*;
}