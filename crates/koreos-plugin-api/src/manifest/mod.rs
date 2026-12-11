//! Plugin manifest and metadata

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Plugin manifest - describes a plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub metadata: PluginMetadata,
    pub capabilities: Vec<crate::capability::Capability>,
    pub dependencies: Vec<PluginDependency>,
    pub entry_points: Vec<EntryPoint>,
    pub configuration: PluginConfiguration,
    pub resources: PluginResources,
}

/// Plugin metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetadata {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub license: String,
    pub homepage: Option<String>,
    pub repository: Option<String>,
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
    pub min_koreos_version: String,
    pub max_koreos_version: Option<String>,
}

/// Plugin dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDependency {
    pub plugin_id: String,
    pub version_range: String,
    pub optional: bool,
    pub reason: String,
}

/// Plugin entry point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryPoint {
    pub name: String,
    pub entry_type: EntryPointType,
    pub wasm_module: String,
    pub export: String,
    pub config_schema: Option<serde_json::Value>,
}

/// Entry point types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryPointType {
    /// Tool that can be called by agents
    Tool,
    /// Workflow node executor
    WorkflowNode,
    /// Event handler
    EventHandler,
    /// Background task
    BackgroundTask,
    /// UI component
    UIComponent,
    /// Command
    Command,
}

/// Plugin configuration schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfiguration {
    pub schema: serde_json::Value,
    pub defaults: HashMap<String, serde_json::Value>,
    pub required: Vec<String>,
}

/// Plugin resource requirements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginResources {
    pub max_memory_mb: u32,
    pub max_cpu_percent: u8,
    pub max_disk_mb: u32,
    pub network_access: bool,
    pub filesystem_access: Vec<String>,
    pub required_env_vars: Vec<String>,
}

impl Default for PluginResources {
    fn default() -> Self {
        Self {
            max_memory_mb: 64,
            max_cpu_percent: 50,
            max_disk_mb: 10,
            network_access: false,
            filesystem_access: vec![],
            required_env_vars: vec![],
        }
    }
}

/// Validated plugin manifest
#[derive(Debug, Clone)]
pub struct ValidatedManifest {
    pub manifest: PluginManifest,
    pub hash: String, // SHA256 of the WASM module
    pub validated_at: chrono::DateTime<chrono::Utc>,
    pub validation_warnings: Vec<String>,
}

impl PluginManifest {
    /// Validate the manifest
    pub fn validate(&self) -> KoreosResult<ValidatedManifest> {
        let mut warnings = Vec::new();

        // Validate metadata
        if self.metadata.id.is_empty() {
            return Err(KoreosError::InvalidPluginManifest {
                reason: "Plugin ID cannot be empty".to_string(),
            });
        }

        if self.metadata.name.is_empty() {
            return Err(KoreosError::InvalidPluginManifest {
                reason: "Plugin name cannot be empty".to_string(),
            });
        }

        if self.metadata.version.is_empty() {
            return Err(KoreosError::InvalidPluginManifest {
                reason: "Plugin version cannot be empty".to_string(),
            });
        }

        // Validate capabilities
        for cap in &self.capabilities {
            if cap.domain.is_empty() || cap.action.is_empty() {
                warnings.push(format!("Invalid capability: {}", cap));
            }
        }

        // Validate entry points
        for ep in &self.entry_points {
            if ep.wasm_module.is_empty() {
                warnings.push(format!("Entry point '{}' has empty WASM module", ep.name));
            }
            if ep.export.is_empty() {
                warnings.push(format!("Entry point '{}' has empty export", ep.name));
            }
        }

        Ok(ValidatedManifest {
            manifest: self.clone(),
            hash: String::new(), // Would be computed from WASM
            validated_at: chrono::Utc::now(),
            validation_warnings: warnings,
        })
    }
}