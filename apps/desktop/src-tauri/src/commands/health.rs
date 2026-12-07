//! Health and Information Commands
//!
//! These commands provide basic health checks and application information.

use crate::StateExt;
use koreos_application::dto::{AppInfoDto, HealthCheckDto};
use koreos_common::Result;
use tauri::{command, State};

/// Health check endpoint
#[command]
pub async fn health_check(state: State<'_, crate::AppState>) -> Result<HealthCheckDto> {
    let app = state.application();
    app.health_check().await
}

/// Get application information
#[command]
pub async fn get_app_info(state: State<'_, crate::AppState>) -> Result<AppInfoDto> {
    let app = state.application();
    Ok(app.get_app_info())
}