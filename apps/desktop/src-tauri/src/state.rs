//! Application State Management
//!
//! This module defines the shared application state that is accessible
//! from Tauri commands.

use std::sync::Arc;

use koreos_application::ApplicationState;

/// Wrapper for the application state to be stored in Tauri's managed state
#[derive(Clone)]
pub struct AppState {
    pub inner: Arc<ApplicationState>,
}

impl AppState {
    /// Get a reference to the inner application state
    pub fn application(&self) -> &ApplicationState {
        &self.inner
    }
}

/// Extension trait for easier access to application state from Tauri commands
pub trait StateExt {
    fn application(&self) -> &ApplicationState;
}

impl StateExt for tauri::State<'_, AppState> {
    fn application(&self) -> &ApplicationState {
        self.inner.application()
    }
}