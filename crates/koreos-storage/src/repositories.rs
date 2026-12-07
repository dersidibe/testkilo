//! Repository Interfaces and Implementations
//!
//! This module defines repository traits and their SQLite implementations.

pub mod workspace;
pub mod project;
pub mod task;
pub mod knowledge;
pub mod document;
pub mod agent;
pub mod workflow;
pub mod integration;
pub mod plugin;
pub mod user;
pub mod settings;
pub mod tag;
pub mod comment;
pub mod attachment;
pub mod activity;
pub mod sync;

pub use workspace::WorkspaceRepository;
pub use project::ProjectRepository;
pub use task::TaskRepository;
pub use knowledge::KnowledgeRepository;
pub use document::DocumentRepository;
pub use agent::AgentRepository;
pub use workflow::WorkflowRepository;
pub use integration::IntegrationRepository;
pub use plugin::PluginRepository;
pub use user::UserRepository;
pub use settings::SettingsRepository;
pub use tag::TagRepository;
pub use comment::CommentRepository;
pub use attachment::AttachmentRepository;
pub use activity::ActivityRepository;
pub use sync::SyncRepository;

use koreos_infrastructure::database::DatabasePool;
use std::sync::Arc;

/// Repository registry for accessing all repositories
pub struct RepositoryRegistry {
    pub workspace: Arc<WorkspaceRepository>,
    pub project: Arc<ProjectRepository>,
    pub task: Arc<TaskRepository>,
    pub knowledge: Arc<KnowledgeRepository>,
    pub document: Arc<DocumentRepository>,
    pub agent: Arc<AgentRepository>,
    pub workflow: Arc<WorkflowRepository>,
    pub integration: Arc<IntegrationRepository>,
    pub plugin: Arc<PluginRepository>,
    pub user: Arc<UserRepository>,
    pub settings: Arc<SettingsRepository>,
    pub tag: Arc<TagRepository>,
    pub comment: Arc<CommentRepository>,
    pub attachment: Arc<AttachmentRepository>,
    pub activity: Arc<ActivityRepository>,
    pub sync: Arc<SyncRepository>,
}

impl RepositoryRegistry {
    pub fn new(database: DatabasePool) -> Self {
        Self {
            workspace: Arc::new(WorkspaceRepository::new(database.clone())),
            project: Arc::new(ProjectRepository::new(database.clone())),
            task: Arc::new(TaskRepository::new(database.clone())),
            knowledge: Arc::new(KnowledgeRepository::new(database.clone())),
            document: Arc::new(DocumentRepository::new(database.clone())),
            agent: Arc::new(AgentRepository::new(database.clone())),
            workflow: Arc::new(WorkflowRepository::new(database.clone())),
            integration: Arc::new(IntegrationRepository::new(database.clone())),
            plugin: Arc::new(PluginRepository::new(database.clone())),
            user: Arc::new(UserRepository::new(database.clone())),
            settings: Arc::new(SettingsRepository::new(database.clone())),
            tag: Arc::new(TagRepository::new(database.clone())),
            comment: Arc::new(CommentRepository::new(database.clone())),
            attachment: Arc::new(AttachmentRepository::new(database.clone())),
            activity: Arc::new(ActivityRepository::new(database.clone())),
            sync: Arc::new(SyncRepository::new(database)),
        }
    }
}

/// Base repository with common functionality
pub struct BaseRepository {
    pool: DatabasePool,
}

impl BaseRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &DatabasePool {
        &self.pool
    }

    pub async fn execute(&self, query: &str) -> koreos_common::error::Result<sqlx::sqlite::SqliteQueryResult> {
        self.pool.execute(query).await
    }

    pub async fn begin_transaction(&self) -> koreos_common::error::Result<sqlx::Transaction<'_, sqlx::Sqlite>> {
        self.pool.begin_transaction().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}