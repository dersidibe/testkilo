//! Plugin registry

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Plugin registry for managing installed plugins
#[derive(Debug)]
pub struct PluginRegistry {
    plugins: Arc<RwLock<HashMap<String, PluginEntry>>>,
    enabled: Arc<RwLock<HashSet<String>>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
            enabled: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    /// Register a plugin
    pub async fn register(&self, entry: PluginEntry) -> KoreosResult<()> {
        let id = entry.manifest.metadata.id.clone();
        
        // Check for conflicts
        if self.plugins.read().await.contains_key(&id) {
            return Err(KoreosError::PluginAlreadyExists { id });
        }

        self.plugins.write().await.insert(id, entry);
        Ok(())
    }

    /// Unregister a plugin
    pub async fn unregister(&self, plugin_id: &str) -> KoreosResult<()> {
        let mut plugins = self.plugins.write().await;
        let mut enabled = self.enabled.write().await;
        
        if plugins.remove(plugin_id).is_none() {
            return Err(KoreosError::PluginNotFound { id: plugin_id.to_string() });
        }
        enabled.remove(plugin_id);
        Ok(())
    }

    /// Get a plugin entry
    pub async fn get(&self, plugin_id: &str) -> Option<PluginEntry> {
        self.plugins.read().await.get(plugin_id).cloned()
    }

    /// List all plugins
    pub async fn list(&self) -> Vec<PluginEntry> {
        self.plugins.read().await.values().cloned().collect()
    }

    /// List enabled plugins
    pub async fn list_enabled(&self) -> Vec<PluginEntry> {
        let enabled = self.enabled.read().await;
        let plugins = self.plugins.read().await;
        enabled.iter()
            .filter_map(|id| plugins.get(id).cloned())
            .collect()
    }

    /// Enable a plugin
    pub async fn enable(&self, plugin_id: &str) -> KoreosResult<()> {
        if !self.plugins.read().await.contains_key(plugin_id) {
            return Err(KoreosError::PluginNotFound { id: plugin_id.to_string() });
        }
        self.enabled.write().await.insert(plugin_id.to_string());
        Ok(())
    }

    /// Disable a plugin
    pub async fn disable(&self, plugin_id: &str) -> KoreosResult<()> {
        self.enabled.write().await.remove(plugin_id);
        Ok(())
    }

    /// Check if plugin is enabled
    pub async fn is_enabled(&self, plugin_id: &str) -> bool {
        self.enabled.read().await.contains(plugin_id)
    }

    /// Get plugins by category
    pub async fn by_category(&self, category: &str) -> Vec<PluginEntry> {
        let plugins = self.plugins.read().await;
        plugins.values()
            .filter(|p| p.manifest.metadata.categories.contains(&category.to_string()))
            .cloned()
            .collect()
    }

    /// Get plugins providing a capability
    pub async fn providing_capability(&self, capability: &crate::capability::Capability) -> Vec<PluginEntry> {
        let plugins = self.plugins.read().await;
        plugins.values()
            .filter(|p| p.manifest.capabilities.iter().any(|c| c.matches(capability)))
            .cloned()
            .collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

use std::collections::HashSet;

/// Plugin registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEntry {
    pub manifest: crate::manifest::PluginManifest,
    pub validated: crate::manifest::ValidatedManifest,
    pub installed_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    pub source: PluginSource,
    pub status: PluginStatus,
}

/// Plugin installation source
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginSource {
    Local { path: String },
    Registry { registry_url: String, package_name: String },
    Git { url: String, rev: String },
    Builtin,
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
}