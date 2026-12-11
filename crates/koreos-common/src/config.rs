//! Configuration Management
//!
//! This module handles application configuration loading from multiple sources:
//! - Environment variables
//! - Configuration files (TOML)
//! - Command line arguments
//! - Default values

use std::path::PathBuf;

use figment::{providers::{Env, Format, Serialized, Toml}, Figment};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::error::{Error, Result};

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    /// Application metadata
    pub app: AppMetadataConfig,

    /// Database configuration
    pub database: DatabaseConfig,

    /// Server configuration (for backend)
    pub server: ServerConfig,

    /// Sync configuration
    pub sync: SyncConfig,

    /// Agent configuration
    pub agent: AgentConfig,

    /// Workflow configuration
    pub workflow: WorkflowConfig,

    /// Plugin configuration
    pub plugin: PluginConfig,

    /// Security configuration
    pub security: SecurityConfig,

    /// Logging configuration
    pub logging: LoggingConfig,

    /// Storage paths
    pub paths: PathsConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppMetadataConfig::default(),
            database: DatabaseConfig::default(),
            server: ServerConfig::default(),
            sync: SyncConfig::default(),
            agent: AgentConfig::default(),
            workflow: WorkflowConfig::default(),
            plugin: PluginConfig::default(),
            security: SecurityConfig::default(),
            logging: LoggingConfig::default(),
            paths: PathsConfig::default(),
        }
    }
}

impl AppConfig {
    /// Load configuration from default locations
    pub fn load() -> Result<Self> {
        Self::load_from(None)
    }

    /// Load configuration from a specific directory
    pub fn load_from(config_dir: Option<PathBuf>) -> Result<Self> {
        let base_dir = config_dir.unwrap_or_else(|| {
            dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("koreos")
        });

        let config_file = base_dir.join("config.toml");
        let local_config_file = base_dir.join("config.local.toml");

        let mut builder = Figment::new()
            .merge(Serialized::defaults(AppConfig::default()))
            .merge(("app.name", "KoreOS"))
            .merge(("app.version", env!("CARGO_PKG_VERSION")))
            .merge(("database.path", base_dir.join("koreos.db").to_string_lossy().to_string()))
            .merge(("server.host", "127.0.0.1"))
            .merge(("server.port", 1421))
            .merge(("sync.enabled", true))
            .merge(("sync.interval_seconds", 300))
            .merge(("agent.enabled", true))
            .merge(("workflow.enabled", true))
            .merge(("plugin.enabled", false))
            .merge(("security.encryption_enabled", true))
            .merge(("logging.level", "info"))
            .merge(("paths.data_dir", base_dir.join("data").to_string_lossy().to_string()))
            .merge(("paths.cache_dir", base_dir.join("cache").to_string_lossy().to_string()))
            .merge(("paths.logs_dir", base_dir.join("logs").to_string_lossy().to_string()));

        // Load main config file if it exists
        if config_file.exists() {
            builder = builder.merge(Toml::file(config_file));
        }

        // Load local config file if it exists (for secrets/overrides)
        if local_config_file.exists() {
            builder = builder.merge(Toml::file(local_config_file));
        }

        // Load from environment variables with KOREOS_ prefix
        builder = builder.merge(Env::prefixed("KOREOS_").global());

        let config: AppConfig = builder.extract()
            .map_err(|e| Error::Configuration { message: e.to_string() })?;

        // Validate configuration
        config.validate()?;

        Ok(config)
    }

    /// Validate configuration values
    fn validate(&self) -> Result<()> {
        if self.server.port == 0 {
            return Err(Error::Configuration {
                message: "Server port cannot be 0".to_string(),
            });
        }

        if self.sync.interval_seconds < 60 {
            warn!("Sync interval is less than 60 seconds, this may cause performance issues");
        }

        if self.database.max_connections < 1 {
            return Err(Error::Configuration {
                message: "Database max_connections must be at least 1".to_string(),
            });
        }

        Ok(())
    }

    /// Get the database URL for SQLite
    pub fn sqlite_url(&self) -> String {
        format!("sqlite:{}?mode=rwc", self.database.path)
    }

    /// Get the database URL for PostgreSQL
    pub fn postgres_url(&self) -> Option<String> {
        self.database.postgres_url.clone()
    }

    /// Ensure all required directories exist
    pub fn ensure_directories(&self) -> Result<()> {
        std::fs::create_dir_all(&self.paths.data_dir)?;
        std::fs::create_dir_all(&self.paths.cache_dir)?;
        std::fs::create_dir_all(&self.paths.logs_dir)?;
        Ok(())
    }
}

/// Application metadata configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppMetadataConfig {
    pub name: String,
    pub version: String,
    pub environment: Environment,
    pub debug: bool,
}

impl Default for AppMetadataConfig {
    fn default() -> Self {
        Self {
            name: "KoreOS".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            environment: Environment::Development,
            debug: cfg!(debug_assertions),
        }
    }
}

/// Deployment environment
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    Development,
    Staging,
    Production,
    Test,
}

impl Default for Environment {
    fn default() -> Self {
        Environment::Development
    }
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseConfig {
    /// SQLite database file path
    pub path: String,

    /// PostgreSQL connection URL (optional, for server)
    pub postgres_url: Option<String>,

    /// Maximum number of connections in pool
    pub max_connections: u32,

    /// Minimum number of connections in pool
    pub min_connections: u32,

    /// Connection timeout in seconds
    pub connect_timeout_seconds: u64,

    /// Idle timeout in seconds
    pub idle_timeout_seconds: u64,

    /// Max lifetime of a connection in seconds
    pub max_lifetime_seconds: u64,

    /// Enable WAL mode for SQLite
    pub wal_mode: bool,

    /// Run migrations on startup
    pub auto_migrate: bool,
}

impl DatabaseConfig {
    /// Get the SQLite connection URL
    pub fn sqlite_url(&self) -> String {
        format!("sqlite://{}", self.path)
    }
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: "koreos.db".to_string(),
            postgres_url: None,
            max_connections: 10,
            min_connections: 1,
            connect_timeout_seconds: 30,
            idle_timeout_seconds: 600,
            max_lifetime_seconds: 3600,
            wal_mode: true,
            auto_migrate: true,
        }
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
    pub request_timeout_seconds: u64,
    pub body_limit_bytes: usize,
    pub enable_cors: bool,
    pub cors_allowed_origins: Vec<String>,
    pub enable_compression: bool,
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 1421,
            workers: num_cpus::get(),
            request_timeout_seconds: 60,
            body_limit_bytes: 10 * 1024 * 1024, // 10 MB
            enable_cors: true,
            cors_allowed_origins: vec!["http://localhost:1420".to_string(), "tauri://localhost".to_string()],
            enable_compression: true,
            tls_cert_path: None,
            tls_key_path: None,
        }
    }
}

/// Synchronization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncConfig {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub batch_size: usize,
    pub max_retries: u32,
    pub retry_base_delay_seconds: u64,
    pub retry_max_delay_seconds: u64,
    pub conflict_resolution: ConflictResolutionStrategy,
    pub auto_resolve_simple_conflicts: bool,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_seconds: 300, // 5 minutes
            batch_size: 100,
            max_retries: 5,
            retry_base_delay_seconds: 2,
            retry_max_delay_seconds: 300,
            conflict_resolution: ConflictResolutionStrategy::ServerWins,
            auto_resolve_simple_conflicts: true,
        }
    }
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolutionStrategy {
    ServerWins,
    ClientWins,
    Manual,
    Merge,
    Timestamp,
}

impl Default for ConflictResolutionStrategy {
    fn default() -> Self {
        ConflictResolutionStrategy::ServerWins
    }
}

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
    pub enabled: bool,
    pub default_provider: String,
    pub default_model: String,
    pub max_concurrent_executions: usize,
    pub default_timeout_seconds: u64,
    pub max_retries: u32,
    pub enable_local_execution: bool,
    pub enable_remote_execution: bool,
    pub allowed_tool_categories: Vec<String>,
    pub require_approval_for: Vec<String>,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            default_provider: "openai".to_string(),
            default_model: "gpt-4o".to_string(),
            max_concurrent_executions: 3,
            default_timeout_seconds: 300,
            max_retries: 2,
            enable_local_execution: true,
            enable_remote_execution: true,
            allowed_tool_categories: vec!["read".to_string(), "write".to_string(), "search".to_string()],
            require_approval_for: vec!["delete".to_string(), "external_communication".to_string(), "destructive".to_string()],
        }
    }
}

/// Workflow configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkflowConfig {
    pub enabled: bool,
    pub max_concurrent_executions: usize,
    pub default_timeout_seconds: u64,
    pub max_node_retries: u32,
    pub enable_approval_nodes: bool,
    pub max_execution_history: usize,
}

impl Default for WorkflowConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_concurrent_executions: 5,
            default_timeout_seconds: 3600,
            max_node_retries: 3,
            enable_approval_nodes: true,
            max_execution_history: 1000,
        }
    }
}

/// Plugin configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginConfig {
    pub enabled: bool,
    pub allow_native_plugins: bool,
    pub allow_wasm_plugins: bool,
    pub allow_remote_plugins: bool,
    pub plugin_directories: Vec<String>,
    pub max_plugins: usize,
    pub sandbox_enabled: bool,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            allow_native_plugins: false,
            allow_wasm_plugins: true,
            allow_remote_plugins: false,
            plugin_directories: vec!["plugins".to_string()],
            max_plugins: 50,
            sandbox_enabled: true,
        }
    }
}

/// Security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityConfig {
    pub encryption_enabled: bool,
    pub encryption_key_rotation_days: u32,
    pub jwt_secret: Option<String>,
    pub jwt_expiration_hours: u64,
    pub jwt_refresh_expiration_days: u64,
    pub argon2_memory_cost: u32,
    pub argon2_time_cost: u32,
    pub argon2_parallelism: u32,
    pub rate_limit_requests_per_minute: u32,
    pub rate_limit_burst: u32,
    pub allowed_file_extensions: Vec<String>,
    pub max_file_size_bytes: u64,
    pub enable_audit_logging: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            encryption_enabled: true,
            encryption_key_rotation_days: 90,
            jwt_secret: None,
            jwt_expiration_hours: 24,
            jwt_refresh_expiration_days: 30,
            argon2_memory_cost: 65536,
            argon2_time_cost: 3,
            argon2_parallelism: 4,
            rate_limit_requests_per_minute: 100,
            rate_limit_burst: 20,
            allowed_file_extensions: vec![
                "md".to_string(), "txt".to_string(), "json".to_string(), "yaml".to_string(), "yml".to_string(), "toml".to_string(),
                "png".to_string(), "jpg".to_string(), "jpeg".to_string(), "gif".to_string(), "webp".to_string(), "svg".to_string(),
                "pdf".to_string(), "doc".to_string(), "docx".to_string(), "xls".to_string(), "xlsx".to_string(), "csv".to_string(),
            ],
            max_file_size_bytes: 50 * 1024 * 1024, // 50 MB
            enable_audit_logging: true,
        }
    }
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub level: String,
    pub format: LogFormat,
    pub output: LogOutput,
    pub file_path: Option<String>,
    pub max_file_size_mb: u64,
    pub max_files: u32,
    pub enable_json: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: LogFormat::Pretty,
            output: LogOutput::Stdout,
            file_path: None,
            max_file_size_mb: 100,
            max_files: 10,
            enable_json: false,
        }
    }
}

/// Log format
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Pretty,
    Json,
    Compact,
}

/// Log output destination
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogOutput {
    Stdout,
    Stderr,
    File,
    Both,
}

/// File system paths configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PathsConfig {
    pub data_dir: String,
    pub cache_dir: String,
    pub logs_dir: String,
    pub plugins_dir: String,
    pub exports_dir: String,
    pub backups_dir: String,
}

impl Default for PathsConfig {
    fn default() -> Self {
        let base = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("koreos");

        Self {
            data_dir: base.join("data").to_string_lossy().to_string(),
            cache_dir: base.join("cache").to_string_lossy().to_string(),
            logs_dir: base.join("logs").to_string_lossy().to_string(),
            plugins_dir: base.join("plugins").to_string_lossy().to_string(),
            exports_dir: base.join("exports").to_string_lossy().to_string(),
            backups_dir: base.join("backups").to_string_lossy().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.app.name, "KoreOS");
        assert!(config.database.wal_mode);
        assert!(config.sync.enabled);
    }

    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default();
        config.server.port = 0;
        assert!(config.validate().is_err());

        config.server.port = 8080;
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_sqlite_url() {
        let config = AppConfig::default();
        let url = config.sqlite_url();
        assert!(url.starts_with("sqlite:"));
        assert!(url.contains("mode=rwc"));
    }
}