//! Workflow definitions

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Workflow definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub version: WorkflowVersion,
    pub metadata: WorkflowMetadata,
    pub nodes: Vec<NodeDefinition>,
    pub connections: Vec<Connection>,
    pub triggers: Vec<TriggerReference>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: Uuid,
}

/// Workflow version
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub label: Option<String>,
}

impl WorkflowVersion {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self { major, minor, patch, label: None }
    }
}

impl std::fmt::Display for WorkflowVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(label) = &self.label {
            write!(f, "v{}.{}.{} ({})", self.major, self.minor, self.patch, label)
        } else {
            write!(f, "v{}.{}.{}", self.major, self.minor, self.patch)
        }
    }
}

/// Workflow metadata
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowMetadata {
    pub tags: Vec<String>,
    pub category: Option<String>,
    pub author: Option<String>,
    pub documentation: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub settings: HashMap<String, serde_json::Value>,
}

/// Node definition in a workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeDefinition {
    pub id: String,
    pub node_type: String,
    pub name: String,
    pub position: Position,
    pub config: serde_json::Value,
    pub inputs: Vec<PortDefinition>,
    pub outputs: Vec<PortDefinition>,
}

/// Position in the visual editor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

/// Port definition for node inputs/outputs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortDefinition {
    pub id: String,
    pub name: String,
    pub port_type: PortType,
    pub required: bool,
    pub schema: Option<serde_json::Value>,
}

/// Port data types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortType {
    Any,
    String,
    Number,
    Boolean,
    Object,
    Array,
    File,
    Stream,
}

/// Connection between nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub source_node: String,
    pub source_port: String,
    pub target_node: String,
    pub target_port: String,
}

/// Reference to a trigger
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerReference {
    pub trigger_id: Uuid,
    pub config: serde_json::Value,
}