//! Task Commands
//!
//! Commands for managing tasks within projects.

use crate::StateExt;
use koreos_application::dto::{
    BulkUpdateTasksDto, CreateTaskDto, TaskDto, TaskListDto, TaskStatsDto, UpdateTaskDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Create a new task
#[command]
pub async fn create_task(
    state: State<'_, crate::AppState>,
    dto: CreateTaskDto,
) -> Result<TaskDto> {
    let app = state.application();
    app.create_task(dto).await
}

/// Get a task by ID
#[command]
pub async fn get_task(state: State<'_, crate::AppState>, id: String) -> Result<TaskDto> {
    let app = state.application();
    app.get_task(&id).await
}

/// List tasks with optional filters
#[command]
pub async fn list_tasks(state: State<'_, crate::AppState>) -> Result<TaskListDto> {
    let app = state.application();
    app.list_tasks().await
}

/// Update a task
#[command]
pub async fn update_task(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateTaskDto,
) -> Result<TaskDto> {
    let app = state.application();
    app.update_task(&id, dto).await
}

/// Delete a task
#[command]
pub async fn delete_task(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_task(&id).await
}

/// Bulk update tasks
#[command]
pub async fn bulk_update_tasks(
    state: State<'_, crate::AppState>,
    dto: BulkUpdateTasksDto,
) -> Result<Vec<TaskDto>> {
    let app = state.application();
    app.bulk_update_tasks(dto).await
}

/// Get task statistics for the current workspace
#[command]
pub async fn get_task_stats(state: State<'_, crate::AppState>) -> Result<TaskStatsDto> {
    let app = state.application();
    app.get_task_stats().await
}