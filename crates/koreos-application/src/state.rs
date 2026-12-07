//! Application State
//!
//! Central application state that holds configuration, database connections,
//! and service instances.

use std::sync::Arc;

use koreos_common::config::AppConfig;
use koreos_events::EventBus;
use koreos_infrastructure::database::DatabasePool;
use koreos_storage::repositories::RepositoryRegistry;

use crate::services::ApplicationService;

/// Main application state
pub struct ApplicationState {
    config: AppConfig,
    database: DatabasePool,
    repositories: RepositoryRegistry,
    event_bus: Arc<EventBus>,
    services: Arc<dyn ApplicationService>,
}

impl ApplicationState {
    /// Create a new application state
    pub fn new(
        config: AppConfig,
        database: DatabasePool,
        repositories: RepositoryRegistry,
        event_bus: Arc<EventBus>,
        services: Arc<dyn ApplicationService>,
    ) -> Self {
        Self {
            config,
            database,
            repositories,
            event_bus,
            services,
        }
    }

    /// Get the application configuration
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Get the database pool
    pub fn database(&self) -> &DatabasePool {
        &self.database
    }

    /// Get the repository registry
    pub fn repositories(&self) -> &RepositoryRegistry {
        &self.repositories
    }

    /// Get the event bus
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }

    /// Get the application services
    pub fn services(&self) -> &Arc<dyn ApplicationService> {
        &self.services
    }

    /// Health check
    pub async fn health_check(&self) -> crate::dto::HealthCheckDto {
        let db_status = if self.database.is_healthy().await {
            "healthy"
        } else {
            "unhealthy"
        };

        crate::dto::HealthCheckDto {
            status: if db_status == "healthy" { "healthy" } else { "degraded" }.to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            database: db_status.to_string(),
            timestamp: chrono::Utc::now(),
        }
    }

    /// Get application info
    pub fn get_app_info(&self) -> crate::dto::AppInfoDto {
        crate::dto::AppInfoDto {
            name: "KoreOS".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            build_date: option_env!("BUILD_DATE").unwrap_or("unknown").to_string(),
            commit_hash: option_env!("GIT_COMMIT").unwrap_or("unknown").to_string(),
            rust_version: option_env!("RUST_VERSION").unwrap_or("unknown").to_string(),
            tauri_version: option_env!("TAURI_VERSION").unwrap_or("unknown").to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}