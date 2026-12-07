//! Settings Commands
//!
//! Commands for managing application settings and data export/import.

use crate::StateExt;
use koreos_application::dto::{
    ExportDataDto, ImportDataDto, SettingsDto, UpdateSettingsDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Get current settings
#[command]
pub async fn get_settings(state: State<'_, crate::AppState>) -> Result<SettingsDto> {
    let app = state.application();
    app.get_settings().await
}

/// Update settings
#[command]
pub async fn update_settings(
    state: State<'_, crate::AppState>,
    dto: UpdateSettingsDto,
) -> Result<SettingsDto> {
    let app = state.application();
    app.update_settings(dto).await
}

/// Export all workspace data
#[command]
pub async fn export_data(state: State<'_, crate::AppState>) -> Result<ExportDataDto> {
    let app = state.application();
    app.export_data().await
}

/// Import workspace data
#[command]
pub async fn import_data(
    state: State<'_, crate::AppState>,
    dto: ImportDataDto,
) -> Result<()> {
    let app = state.application();
    app.import_data(dto).await
}