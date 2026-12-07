//! Tauri Command Modules
//!
//! This module re-exports all command modules for the Tauri application.
//! Each submodule contains commands related to a specific domain.

pub mod workspace;
pub mod project;
pub mod task;
pub mod knowledge;
pub mod document;
pub mod search;
pub mod settings;
pub mod health;

// Re-export commonly used types
pub use crate::state::StateExt;
pub use koreos_application::dto::*;
pub use koreos_domain::*;
pub use koreos_common::Result;