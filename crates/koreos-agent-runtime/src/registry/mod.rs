//! Tool registry for agent runtime

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Tool specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolSpec {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: String,
    pub input_schema: serde_json::Value, // JSON Schema
    pub output_schema: serde_json::Value, // JSON Schema
    pub requires_approval: bool,
    pub risk_level: ToolRiskLevel,
    pub tags: Vec<String>,
    pub version: String,
    pub author: String,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Tool risk levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolRiskLevel {
    Safe,
    Low,
    Medium,
    High,
    Critical,
}

/// Tool registry for managing available tools
#[derive(Debug)]
pub struct ToolRegistry {
    tools: Arc<RwLock<HashMap<String, ToolSpec>>>,
    categories: Arc<RwLock<HashMap<String, Vec<String>>>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: Arc::new(RwLock::new(HashMap::new())),
            categories: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new tool
    pub async fn register(&self, spec: ToolSpec) -> KoreosResult<()> {
        let mut tools = self.tools.write().await;
        let mut categories = self.categories.write().await;
        
        let name = spec.name.clone();
        let category = spec.category.clone();
        
        tools.insert(name.clone(), spec);
        categories.entry(category).or_default().push(name);
        
        Ok(())
    }

    /// Unregister a tool
    pub async fn unregister(&self, name: &str) -> KoreosResult<()> {
        let mut tools = self.tools.write().await;
        let mut categories = self.categories.write().await;
        
        if let Some(spec) = tools.remove(name) {
            if let Some(cat_tools) = categories.get_mut(&spec.category) {
                cat_tools.retain(|n| n != name);
            }
            Ok(())
        } else {
            Err(KoreosError::ToolNotFound { name: name.to_string() })
        }
    }

    /// Get a tool specification
    pub async fn get(&self, name: &str) -> Option<ToolSpec> {
        self.tools.read().await.get(name).cloned()
    }

    /// List all tools
    pub async fn list(&self) -> Vec<ToolSpec> {
        self.tools.read().await.values().cloned().collect()
    }

    /// List tools by category
    pub async fn list_by_category(&self, category: &str) -> Vec<ToolSpec> {
        let tools = self.tools.read().await;
        tools.values()
            .filter(|t| t.category == category)
            .cloned()
            .collect()
    }

    /// Get all categories
    pub async fn categories(&self) -> Vec<String> {
        self.categories.read().await.keys().cloned().collect()
    }

    /// Search tools by tag
    pub async fn search_by_tag(&self, tag: &str) -> Vec<ToolSpec> {
        let tools = self.tools.read().await;
        tools.values()
            .filter(|t| t.tags.contains(&tag.to_string()))
            .cloned()
            .collect()
    }

    /// Check if tool requires approval
    pub async fn requires_approval(&self, name: &str) -> bool {
        self.tools.read().await.get(name).map(|t| t.requires_approval).unwrap_or(false)
    }

    /// Get tool risk level
    pub async fn risk_level(&self, name: &str) -> Option<ToolRiskLevel> {
        self.tools.read().await.get(name).map(|t| t.risk_level)
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Built-in tool categories
pub mod categories {
    pub const FILE_SYSTEM: &str = "file_system";
    pub const WEB: &str = "web";
    pub const DATABASE: &str = "database";
    pub const CODE: &str = "code";
    pub const COMMUNICATION: &str = "communication";
    pub const ANALYSIS: &str = "analysis";
    pub const AUTOMATION: &str = "automation";
    pub const CUSTOM: &str = "custom";
}