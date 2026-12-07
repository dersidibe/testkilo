//! Database Infrastructure
//!
//! Database connection pooling and migration management.

use std::sync::Arc;
use std::time::Duration;

use sqlx::{sqlite::SqlitePoolOptions, SqlitePool, Pool, Sqlite, migrate::Migrator};
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

use koreos_common::config::DatabaseConfig;
use koreos_common::error::{Error, Result};

/// Database connection pool wrapper
#[derive(Clone)]
pub struct DatabasePool {
    pool: SqlitePool,
    config: DatabaseConfig,
    migration_status: Arc<RwLock<MigrationStatus>>,
}

/// Migration status
#[derive(Debug, Clone, Default)]
pub struct MigrationStatus {
    pub applied: Vec<String>,
    pub pending: Vec<String>,
    pub last_run: Option<chrono::DateTime<chrono::Utc>>,
    pub is_running: bool,
}

impl DatabasePool {
    /// Create a new database pool from configuration
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(Duration::from_secs(config.connect_timeout_seconds))
            .idle_timeout(Duration::from_secs(config.idle_timeout_seconds))
            .max_lifetime(Duration::from_secs(config.max_lifetime_seconds))
            .connect_with(
                config.sqlite_url().parse::<sqlx::sqlite::SqliteConnectOptions>()?
                    .create_if_missing(true)
                    .journal_mode(if config.wal_mode { sqlx::sqlite::SqliteJournalMode::Wal } else { sqlx::sqlite::SqliteJournalMode::Default })
                    .foreign_keys(true)
                    .busy_timeout(Duration::from_secs(30)),
            )
            .await?;

        info!("Database pool created with {} max connections", config.max_connections);

        Ok(Self {
            pool,
            config: config.clone(),
            migration_status: Arc::new(RwLock::new(MigrationStatus::default())),
        })
    }

    /// Create from existing SQLite pool (for Tauri plugin)
    pub fn from_sqlite_pool(pool: SqlitePool) -> Self {
        Self {
            pool,
            config: DatabaseConfig::default(),
            migration_status: Arc::new(RwLock::new(MigrationStatus::default())),
        }
    }

    /// Get the underlying SQLx pool
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Get a reference to the pool for sqlx queries
    pub fn as_pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Check if database is healthy
    pub async fn is_healthy(&self) -> bool {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .is_ok()
    }

    /// Run database migrations
    pub async fn migrate(&self, migrator: &Migrator) -> Result<()> {
        let mut status = self.migration_status.write().await;
        
        if status.is_running {
            return Err(Error::Migration {
                message: "Migration already in progress".to_string(),
            });
        }

        status.is_running = true;
        drop(status);

        info!("Running database migrations");

        match migrator.run(&self.pool).await {
            Ok(_) => {
                info!("Database migrations completed successfully");
                let mut status = self.migration_status.write().await;
                status.is_running = false;
                status.last_run = Some(chrono::Utc::now());
                Ok(())
            }
            Err(e) => {
                error!("Database migration failed: {}", e);
                let mut status = self.migration_status.write().await;
                status.is_running = false;
                Err(Error::Migration {
                    message: e.to_string(),
                })
            }
        }
    }

    /// Get migration status
    pub async fn migration_status(&self) -> MigrationStatus {
        self.migration_status.read().await.clone()
    }

    /// Begin a transaction
    pub async fn begin_transaction(&self) -> Result<sqlx::Transaction<'_, Sqlite>> {
        self.pool.begin().await.map_err(Into::into)
    }

    /// Execute a query
    pub async fn execute(&self, query: &str) -> Result<sqlx::sqlite::SqliteQueryResult> {
        sqlx::query(query)
            .execute(&self.pool)
            .await
            .map_err(Into::into)
    }

    /// Close the pool
    pub async fn close(&self) {
        self.pool.close().await;
        info!("Database pool closed");
    }
}

/// Database configuration (re-export from common for convenience)
pub use koreos_common::config::DatabaseConfig;

/// Migration runner for managing schema migrations
pub struct MigrationRunner {
    migrator: Migrator,
}

impl MigrationRunner {
    /// Create a new migration runner
    pub fn new(migrator: Migrator) -> Self {
        Self { migrator }
    }

    /// Get the migrator
    pub fn migrator(&self) -> &Migrator {
        &self.migrator
    }

    /// Run migrations on a pool
    pub async fn run(&self, pool: &SqlitePool) -> Result<()> {
        self.migrator.run(pool).await.map_err(Into::into)
    }

    /// Get migration info
    pub async fn list_migrations(&self, pool: &SqlitePool) -> Result<Vec<sqlx::migrate::MigrationInfo>> {
        self.migrator.list_migrations(pool).await.map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koreos_common::config::DatabaseConfig;

    #[tokio::test]
    async fn test_database_pool_creation() {
        let config = DatabaseConfig {
            path: ":memory:".to_string(),
            ..Default::default()
        };
        
        let pool = DatabasePool::new(&config).await;
        assert!(pool.is_ok());
    }
}