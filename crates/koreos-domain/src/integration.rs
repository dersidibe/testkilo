//! Integration Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, IntegrationId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Integration entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Integration {
    pub id: IntegrationId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub provider: String,
    pub category: IntegrationCategory,
    pub integration_type: IntegrationType,
    pub config: IntegrationConfig,
    pub auth: IntegrationAuth,
    pub capabilities: Vec<IntegrationCapability>,
    pub status: IntegrationStatus,
    pub is_enabled: bool,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

impl Integration {
    pub fn new(workspace_id: WorkspaceId, name: String, provider: String, created_by: EntityId) -> Self {
        let now = Utc::now();
        Self {
            id: IntegrationId::new(),
            workspace_id,
            name,
            description: None,
            provider,
            category: IntegrationCategory::Other,
            integration_type: IntegrationType::Api,
            config: IntegrationConfig::default(),
            auth: IntegrationAuth::None,
            capabilities: Vec::new(),
            status: IntegrationStatus::Disconnected,
            is_enabled: true,
            last_sync_at: None,
            last_error: None,
            tags: Vec::new(),
            custom_fields: HashMap::new(),
            created_by,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }
}

/// Integration category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationCategory {
    VersionControl,
    Communication,
    ProjectManagement,
    Calendar,
    Email,
    Storage,
    Database,
    Monitoring,
    Analytics,
    AI,
    Custom,
    Other,
}
impl std::fmt::Display for IntegrationCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrationCategory::VersionControl => write!(f, "version_control"),
            IntegrationCategory::Communication => write!(f, "communication"),
            IntegrationCategory::ProjectManagement => write!(f, "project_management"),
            IntegrationCategory::Calendar => write!(f, "calendar"),
            IntegrationCategory::Email => write!(f, "email"),
            IntegrationCategory::Storage => write!(f, "storage"),
            IntegrationCategory::Database => write!(f, "database"),
            IntegrationCategory::Monitoring => write!(f, "monitoring"),
            IntegrationCategory::Analytics => write!(f, "analytics"),
            IntegrationCategory::AI => write!(f, "a_i"),
            IntegrationCategory::Custom => write!(f, "custom"),
            IntegrationCategory::Other => write!(f, "other"),
        }
    }
}

/// Integration type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationType {
    Api,
    Webhook,
    OAuth,
    App,
    Plugin,
    Custom,
}
impl std::fmt::Display for IntegrationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrationType::Api => write!(f, "api"),
            IntegrationType::Webhook => write!(f, "webhook"),
            IntegrationType::OAuth => write!(f, "o_auth"),
            IntegrationType::App => write!(f, "app"),
            IntegrationType::Plugin => write!(f, "plugin"),
            IntegrationType::Custom => write!(f, "custom"),
        }
    }
}

/// Integration configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct IntegrationConfig {
    pub base_url: Option<String>,
    pub api_version: Option<String>,
    pub timeout_seconds: u32,
    pub rate_limit: Option<u32>,
    pub custom_config: HashMap<String, serde_json::Value>,
}

/// Integration authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum IntegrationAuth {
    None,
    ApiKey { key: String },
    BearerToken { token: String },
    BasicAuth { username: String, password: String },
    OAuth2 {
        client_id: String,
        client_secret: String,
        access_token: Option<String>,
        refresh_token: Option<String>,
        expires_at: Option<DateTime<Utc>>,
        scopes: Vec<String>,
    },
    Jwt { token: String },
    Custom { config: HashMap<String, serde_json::Value> },
}

/// Integration capability
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct IntegrationCapability {
    pub id: String,
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub capability_type: CapabilityType,
    pub config_schema: Option<serde_json::Value>,
    pub is_enabled: bool,
}

/// Capability type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityType {
    Read,
    Write,
    Delete,
    Webhook,
    Sync,
    Trigger,
    Action,
    Query,
    Mutation,
    Subscription,
}

/// Integration status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationStatus {
    Disconnected,
    Connecting,
    Connected,
    Error,
    RateLimited,
    Disabled,
    Expired,
}
impl std::fmt::Display for IntegrationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntegrationStatus::Disconnected => write!(f, "disconnected"),
            IntegrationStatus::Connecting => write!(f, "connecting"),
            IntegrationStatus::Connected => write!(f, "connected"),
            IntegrationStatus::Error => write!(f, "error"),
            IntegrationStatus::RateLimited => write!(f, "rate_limited"),
            IntegrationStatus::Disabled => write!(f, "disabled"),
            IntegrationStatus::Expired => write!(f, "expired"),
        }
    }
}