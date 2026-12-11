//! Error Types
//!
//! This module defines the core error types used throughout KoreOS.
//! It provides a structured error hierarchy with proper error codes
//! and context for debugging and user-facing messages.

use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Result type alias for KoreOS operations
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for KoreOS
#[derive(Error, Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Error {
    /// Configuration error
    #[error("Configuration error: {message}")]
    Configuration { message: String },

    /// Database error
    #[error("Database error: {message}")]
    Database { message: String },

    /// Migration error
    #[error("Migration error: {message}")]
    Migration { message: String },

    /// Entity not found
    #[error("Entity not found: {entity_type} with id {id}")]
    NotFound { entity_type: String, id: String },

    /// Entity already exists
    #[error("Entity already exists: {entity_type} with {field} = {value}")]
    AlreadyExists {
        entity_type: String,
        field: String,
        value: String,
    },

    /// Validation error
    #[error("Validation error: {message}")]
    Validation { message: String },

    /// Multiple validation errors
    #[error("Validation failed")]
    ValidationErrors(ValidationErrors),

    /// Authorization error
    #[error("Authorization denied: {message}")]
    Authorization { message: String },

    /// Authentication error
    #[error("Authentication failed: {message}")]
    Authentication { message: String },

    /// Permission denied
    #[error("Permission denied: {action} on {resource}")]
    PermissionDenied { action: String, resource: String },

    /// Workspace not accessible
    #[error("Workspace not accessible: {workspace_id}")]
    WorkspaceNotAccessible { workspace_id: String },

    /// Concurrency conflict
    #[error("Concurrency conflict: {message}")]
    ConcurrencyConflict { message: String },

    /// Synchronization error
    #[error("Synchronization error: {message}")]
    Sync { message: String },

    /// Conflict during synchronization
    #[error("Sync conflict: {entity_type} {id} - {details}")]
    SyncConflict {
        entity_type: String,
        id: String,
        details: String,
    },

    /// Agent execution error
    #[error("Agent execution error: {message}")]
    AgentExecution { message: String },

    /// Agent tool error
    #[error("Agent tool error: {tool_name} - {message}")]
    AgentTool {
        tool_name: String,
        message: String,
    },

    /// Agent approval required
    #[error("Agent approval required: {action}")]
    AgentApprovalRequired { action: String },

    /// Workflow error
    #[error("Workflow error: {message}")]
    Workflow { message: String },

    /// Workflow validation error
    #[error("Workflow validation error: {message}")]
    WorkflowValidation { message: String },

    /// Workflow execution error
    #[error("Workflow execution error: {node_id} - {message}")]
    WorkflowExecution { node_id: String, message: String },

    /// Plugin error
    #[error("Plugin error: {plugin_id} - {message}")]
    Plugin { plugin_id: String, message: String },

    /// Plugin not found
    #[error("Plugin not found: {plugin_id}")]
    PluginNotFound { plugin_id: String },

    /// Plugin permission denied
    #[error("Plugin permission denied: {plugin_id} - {permission}")]
    PluginPermissionDenied { plugin_id: String, permission: String },

    /// Integration error
    #[error("Integration error: {integration_id} - {message}")]
    Integration {
        integration_id: String,
        message: String,
    },

    /// External API error
    #[error("External API error: {service} - {message}")]
    ExternalApi { service: String, message: String },

    /// Rate limit exceeded
    #[error("Rate limit exceeded: {service} - retry after {retry_after_seconds}s")]
    RateLimited {
        service: String,
        retry_after_seconds: u64,
    },

    /// Network error
    #[error("Network error: {message}")]
    Network { message: String },

    /// Timeout error
    #[error("Operation timed out: {operation} after {timeout_seconds}s")]
    Timeout {
        operation: String,
        timeout_seconds: u64,
    },

    /// Serialization error
    #[error("Serialization error: {message}")]
    Serialization { message: String },

    /// Deserialization error
    #[error("Deserialization error: {message}")]
    Deserialization { message: String },

    /// File system error
    #[error("File system error: {path} - {message}")]
    FileSystem { path: String, message: String },

    /// I/O error
    #[error("I/O error: {message}")]
    Io { message: String },

    /// Encryption error
    #[error("Encryption error: {message}")]
    Encryption { message: String },

    /// Decryption error
    #[error("Decryption error: {message}")]
    Decryption { message: String },

    /// Invalid input
    #[error("Invalid input: {field} - {message}")]
    InvalidInput { field: String, message: String },

    /// Invalid state transition
    #[error("Invalid state transition: {entity_type} from {from} to {to}")]
    InvalidStateTransition {
        entity_type: String,
        from: String,
        to: String,
    },

    /// Resource exhausted
    #[error("Resource exhausted: {resource} - {details}")]
    ResourceExhausted { resource: String, details: String },

    /// Feature not implemented
    #[error("Feature not implemented: {feature}")]
    NotImplemented { feature: String },

    /// Internal error
    #[error("Internal error: {message}")]
    Internal { message: String },

    /// Unknown error
    #[error("Unknown error: {message}")]
    Unknown { message: String },
}

impl Error {
    /// Get the error code for this error
    pub fn code(&self) -> ErrorCode {
        match self {
            Error::Configuration { .. } => ErrorCode::Configuration,
            Error::Database { .. } => ErrorCode::Database,
            Error::Migration { .. } => ErrorCode::Migration,
            Error::NotFound { .. } => ErrorCode::NotFound,
            Error::AlreadyExists { .. } => ErrorCode::AlreadyExists,
            Error::Validation { .. } => ErrorCode::Validation,
            Error::ValidationErrors(_) => ErrorCode::Validation,
            Error::Authorization { .. } => ErrorCode::Authorization,
            Error::Authentication { .. } => ErrorCode::Authentication,
            Error::PermissionDenied { .. } => ErrorCode::PermissionDenied,
            Error::WorkspaceNotAccessible { .. } => ErrorCode::WorkspaceNotAccessible,
            Error::ConcurrencyConflict { .. } => ErrorCode::ConcurrencyConflict,
            Error::Sync { .. } => ErrorCode::Sync,
            Error::SyncConflict { .. } => ErrorCode::SyncConflict,
            Error::AgentExecution { .. } => ErrorCode::AgentExecution,
            Error::AgentTool { .. } => ErrorCode::AgentTool,
            Error::AgentApprovalRequired { .. } => ErrorCode::AgentApprovalRequired,
            Error::Workflow { .. } => ErrorCode::Workflow,
            Error::WorkflowValidation { .. } => ErrorCode::WorkflowValidation,
            Error::WorkflowExecution { .. } => ErrorCode::WorkflowExecution,
            Error::Plugin { .. } => ErrorCode::Plugin,
            Error::PluginNotFound { .. } => ErrorCode::PluginNotFound,
            Error::PluginPermissionDenied { .. } => ErrorCode::PluginPermissionDenied,
            Error::Integration { .. } => ErrorCode::Integration,
            Error::ExternalApi { .. } => ErrorCode::ExternalApi,
            Error::RateLimited { .. } => ErrorCode::RateLimited,
            Error::Network { .. } => ErrorCode::Network,
            Error::Timeout { .. } => ErrorCode::Timeout,
            Error::Serialization { .. } => ErrorCode::Serialization,
            Error::Deserialization { .. } => ErrorCode::Deserialization,
            Error::FileSystem { .. } => ErrorCode::FileSystem,
            Error::Io { .. } => ErrorCode::Io,
            Error::Encryption { .. } => ErrorCode::Encryption,
            Error::Decryption { .. } => ErrorCode::Decryption,
            Error::InvalidInput { .. } => ErrorCode::InvalidInput,
            Error::InvalidStateTransition { .. } => ErrorCode::InvalidStateTransition,
            Error::ResourceExhausted { .. } => ErrorCode::ResourceExhausted,
            Error::NotImplemented { .. } => ErrorCode::NotImplemented,
            Error::Internal { .. } => ErrorCode::Internal,
            Error::Unknown { .. } => ErrorCode::Unknown,
        }
    }

    /// Check if this error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Error::Network { .. }
                | Error::Timeout { .. }
                | Error::RateLimited { .. }
                | Error::Database { .. }
                | Error::ConcurrencyConflict { .. }
                | Error::ExternalApi { .. }
                | Error::Sync { .. }
        )
    }

    /// Check if this error is a client error (4xx)
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            Error::Validation { .. }
                | Error::ValidationErrors(_)
                | Error::NotFound { .. }
                | Error::AlreadyExists { .. }
                | Error::Authorization { .. }
                | Error::Authentication { .. }
                | Error::PermissionDenied { .. }
                | Error::WorkspaceNotAccessible { .. }
                | Error::InvalidInput { .. }
                | Error::InvalidStateTransition { .. }
                | Error::AgentApprovalRequired { .. }
                | Error::WorkflowValidation { .. }
                | Error::PluginPermissionDenied { .. }
        )
    }

    /// Check if this error is a server error (5xx)
    pub fn is_server_error(&self) -> bool {
        matches!(
            self,
            Error::Internal { .. }
                | Error::Database { .. }
                | Error::Migration { .. }
                | Error::Encryption { .. }
                | Error::Decryption { .. }
                | Error::FileSystem { .. }
                | Error::Io { .. }
                | Error::NotImplemented { .. }
        )
    }
}

/// Error codes for programmatic handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    Configuration,
    Database,
    Migration,
    NotFound,
    AlreadyExists,
    Validation,
    Authorization,
    Authentication,
    PermissionDenied,
    WorkspaceNotAccessible,
    ConcurrencyConflict,
    Sync,
    SyncConflict,
    AgentExecution,
    AgentTool,
    AgentApprovalRequired,
    Workflow,
    WorkflowValidation,
    WorkflowExecution,
    Plugin,
    PluginNotFound,
    PluginPermissionDenied,
    Integration,
    ExternalApi,
    RateLimited,
    Network,
    Timeout,
    Serialization,
    Deserialization,
    FileSystem,
    Io,
    Encryption,
    Decryption,
    InvalidInput,
    InvalidStateTransition,
    ResourceExhausted,
    NotImplemented,
    Internal,
    Unknown,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Structured validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub code: String,
    pub message: String,
    pub value: Option<serde_json::Value>,
}

impl ValidationError {
    pub fn new(field: impl Into<String>, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            code: code.into(),
            message: message.into(),
            value: None,
        }
    }

    pub fn with_value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }
}

/// Collection of validation errors
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidationErrors(pub Vec<ValidationError>);

impl std::fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            write!(f, "no validation errors")
        } else {
            for (i, err) in self.0.iter().enumerate() {
                if i > 0 {
                    write!(f, "; ")?;
                }
                write!(f, "{}: {} ({})", err.field, err.message, err.code)?;
            }
            Ok(())
        }
    }
}

impl ValidationErrors {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn add(&mut self, error: ValidationError) {
        self.0.push(error);
    }

    pub fn add_field(&mut self, field: impl Into<String>, code: impl Into<String>, message: impl Into<String>) {
        self.add(ValidationError::new(field, code, message));
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn into_result(self) -> Result<()> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(Error::ValidationErrors(self))
        }
    }
}

impl From<Vec<ValidationError>> for ValidationErrors {
    fn from(errors: Vec<ValidationError>) -> Self {
        Self(errors)
    }
}

impl From<ValidationErrors> for Error {
    fn from(errors: ValidationErrors) -> Self {
        Error::ValidationErrors(errors)
    }
}

/// Convert from sqlx::Error
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Error::NotFound {
                entity_type: "unknown".to_string(),
                id: "unknown".to_string(),
            },
            sqlx::Error::Database(db_err) => {
                if db_err.is_unique_violation() {
                    Error::AlreadyExists {
                        entity_type: "unknown".to_string(),
                        field: "unknown".to_string(),
                        value: "unknown".to_string(),
                    }
                } else if db_err.is_foreign_key_violation() {
                    Error::Validation {
                        message: format!("Foreign key constraint violated: {}", db_err.message()),
                    }
                } else {
                    Error::Database {
                        message: db_err.to_string(),
                    }
                }
            }
            _ => Error::Database {
                message: err.to_string(),
            },
        }
    }
}

/// Convert from sqlx::migrate::MigrateError
impl From<sqlx::migrate::MigrateError> for Error {
    fn from(err: sqlx::migrate::MigrateError) -> Self {
        Error::Migration {
            message: err.to_string(),
        }
    }
}

/// Convert from anyhow::Error
impl From<anyhow::Error> for Error {
    fn from(err: anyhow::Error) -> Self {
        Error::Internal {
            message: err.to_string(),
        }
    }
}

/// Convert from serde_json::Error
impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        if err.is_data() {
            Error::Deserialization {
                message: err.to_string(),
            }
        } else {
            Error::Serialization {
                message: err.to_string(),
            }
        }
    }
}

/// Convert from std::io::Error
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io {
            message: err.to_string(),
        }
    }
}

/// Convert from validator::ValidationErrors
impl From<validator::ValidationErrors> for Error {
    fn from(errors: validator::ValidationErrors) -> Self {
        let validation_errors: Vec<ValidationError> = errors
            .field_errors()
            .iter()
            .flat_map(|(field, errors)| {
                errors.iter().map(move |e| ValidationError {
                    field: field.to_string(),
                    code: e.code.to_string(),
                    message: e.message.as_ref().map(|m| m.to_string()).unwrap_or_else(|| "Validation failed".to_string()),
                    value: None,
                })
            })
            .collect();
        Error::ValidationErrors(ValidationErrors(validation_errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_codes() {
        let err = Error::NotFound {
            entity_type: "Task".to_string(),
            id: "123".to_string(),
        };
        assert_eq!(err.code(), ErrorCode::NotFound);
        assert!(err.is_client_error());
        assert!(!err.is_server_error());
    }

    #[test]
    fn test_retryable_errors() {
        let err = Error::Network {
            message: "connection refused".to_string(),
        };
        assert!(err.is_retryable());
    }

    #[test]
    fn test_validation_errors() {
        let mut errors = ValidationErrors::new();
        errors.add_field("email", "invalid_format", "Invalid email format");
        errors.add_field("name", "too_short", "Name must be at least 2 characters");
        assert_eq!(errors.len(), 2);
        assert!(!errors.is_empty());
    }
}