//! Project Commands
//!
//! Commands for managing projects within a workspace.

use crate::StateExt;
use koreos_application::dto::{
    CreateProjectDto, ProjectDto, ProjectListDto, UpdateProjectDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Create a new project
#[command]
pub async fn create_project(
    state: State<'_, crate::AppState>,
    dto: CreateProjectDto,
) -> Result<ProjectDto> {
    let app = state.application();
    app.create_project(dto).await
}

/// Get a project by ID
#[command]
pub async fn get_project(
    state: State<'_, crate::AppState>,
    id: String,
) -> Result<ProjectDto> {
    let app = state.application();
    app.get_project(&id).await
}

/// List projects for the current workspace
#[command]
pub async fn list_projects(state: State<'_, crate::AppState>) -> Result<ProjectListDto> {
    let app = state.application();
    app.list_projects().await
}

/// Update a project
#[command]
pub async fn update_project(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateProjectDto,
) -> Result<ProjectDto> {
    let app = state.application();
    app.update_project(&id, dto).await
}

/// Delete a project
#[command]
pub async fn delete_project(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_project(&id).await
}