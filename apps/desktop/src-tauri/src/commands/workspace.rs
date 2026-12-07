//! Workspace Commands
//!
//! Commands for managing workspaces.

use crate::StateExt;
use koreos_application::dto::{
    CreateWorkspaceDto, UpdateWorkspaceDto, WorkspaceDto, WorkspaceListDto, WorkspaceSwitchDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Create a new workspace
#[command]
pub async fn create_workspace(
    state: State<'_, crate::AppState>,
    dto: CreateWorkspaceDto,
) -> Result<WorkspaceDto> {
    let app = state.application();
    app.create_workspace(dto).await
}

/// Get a workspace by ID
#[command]
pub async fn get_workspace(
    state: State<'_, crate::AppState>,
    id: String,
) -> Result<WorkspaceDto> {
    let app = state.application();
    app.get_workspace(&id).await
}

/// List all workspaces for the current user
#[command]
pub async fn list_workspaces(state: State<'_, crate::AppState>) -> Result<WorkspaceListDto> {
    let app = state.application();
    app.list_workspaces().await
}

/// Update a workspace
#[command]
pub async fn update_workspace(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateWorkspaceDto,
) -> Result<WorkspaceDto> {
    let app = state.application();
    app.update_workspace(&id, dto).await
}

/// Delete (archive) a workspace
#[command]
pub async fn delete_workspace(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_workspace(&id).await
}

/// Switch the active workspace
#[command]
pub async fn switch_workspace(
    state: State<'_, crate::AppState>,
    dto: WorkspaceSwitchDto,
) -> Result<WorkspaceDto> {
    let app = state.application();
    app.switch_workspace(dto).await
}