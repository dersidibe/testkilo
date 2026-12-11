//! Plugin Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, PluginId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Plugin entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Plugin {
    pub id: PluginId,
    pub workspace_id: WorkspaceId,
    pub manifest: PluginManifest,
    pub status: PluginStatus,
    pub permissions: Vec<PluginPermission>,
    pub configuration: HashMap<String, serde_json::Value>,
    pub installed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub enabled_at: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub is_enabled: bool,
}

impl Plugin {
    pub fn new(workspace_id: WorkspaceId, manifest: PluginManifest) -> Self {
        let now = Utc::now();
        Self {
            id: PluginId::new(),
            workspace_id,
            manifest,
            status: PluginStatus::Installed,
            permissions: Vec::new(),
            configuration: HashMap::new(),
            installed_at: now,
            updated_at: now,
            enabled_at: None,
            last_error: None,
            is_enabled: false,
        }
    }
}

/// Plugin manifest
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub author: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub license: Option<String>,
    pub keywords: Vec<String>,
    pub category: PluginCategory,
    pub entry_point: String,
    pub api_version: String,
    pub min_koreos_version: String,
    pub max_koreos_version: Option<String>,
    pub permissions: Vec<PluginPermission>,
    pub capabilities: Vec<PluginCapability>,
    pub configuration_schema: Option<serde_json::Value>,
    pub dependencies: Vec<PluginDependency>,
    pub provides: Vec<String>,
    pub icon: Option<String>,
    pub screenshots: Vec<String>,
}

/// Plugin category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCategory {
    UiExtension,
    DataConnector,
    WorkflowAction,
    AgentTool,
    ImportExport,
    Theme,
    Language,
    Utility,
    Other,
}

/// Plugin permission
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PluginPermission {
    pub permission: PluginPermissionType,
    pub reason: String,
    pub is_required: bool,
}

/// Plugin permission type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginPermissionType {
    ReadTasks,
    WriteTasks,
    DeleteTasks,
    ReadProjects,
    WriteProjects,
    ReadKnowledge,
    WriteKnowledge,
    ReadDocuments,
    WriteDocuments,
    ExecuteWorkflows,
    ManageAgents,
    AccessIntegrations,
    SendNotifications,
    AccessWeb,
    ExecuteCode,
    AccessFilesystem,
    ReadSettings,
    WriteSettings,
    ManagePlugins,
    Custom,
}

/// Plugin capability
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PluginCapability {
    pub id: String,
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub capability_type: PluginCapabilityType,
    pub input_schema: Option<serde_json::Value>,
    pub output_schema: Option<serde_json::Value>,
    pub configuration_schema: Option<serde_json::Value>,
}

/// Plugin capability type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCapabilityType {
    UiComponent,
    DataSource,
    WorkflowNode,
    AgentTool,
    ImportFormat,
    ExportFormat,
    Command,
    Hook,
    Custom,
}

/// Plugin dependency
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PluginDependency {
    pub plugin_id: String,
    pub version_range: String,
    pub is_optional: bool,
}

/// Plugin status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginStatus {
    Installed,
    Enabled,
    Disabled,
    Error,
    Updating,
    Removing,
    Incompatible,
}
impl std::fmt::Display for PluginStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginStatus::Installed => write!(f, "installed"),
            PluginStatus::Enabled => write!(f, "enabled"),
            PluginStatus::Disabled => write!(f, "disabled"),
            PluginStatus::Error => write!(f, "error"),
            PluginStatus::Updating => write!(f, "updating"),
            PluginStatus::Removing => write!(f, "removing"),
            PluginStatus::Incompatible => write!(f, "incompatible"),
        }
    }
}