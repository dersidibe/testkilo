//! Workflow node definitions

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Node in a workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub node_type: NodeType,
    pub name: String,
    pub config: NodeConfig,
    pub position: Position,
    pub inputs: Vec<NodePort>,
    pub outputs: Vec<NodePort>,
}

/// Types of workflow nodes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    /// Start node - entry point
    Start,
    /// End node - exit point
    End,
    /// Task/Action node - performs work
    Task,
    /// Condition node - branching logic
    Condition,
    /// Parallel node - runs branches in parallel
    Parallel,
    /// Loop node - iterates over collection
    Loop,
    /// Subworkflow node - calls another workflow
    Subworkflow,
    /// Human approval node
    Approval,
    /// Delay/wait node
    Delay,
    /// Transform node - data transformation
    Transform,
    /// Custom node type
    Custom,
}

/// Node configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConfig {
    pub executor: Option<String>, // Node executor type
    pub timeout_ms: Option<u64>,
    pub retry_policy: Option<RetryPolicy>,
    pub parameters: HashMap<String, serde_json::Value>,
    pub metadata: HashMap<String, serde_json::Value>,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            executor: None,
            timeout_ms: Some(60_000),
            retry_policy: None,
            parameters: HashMap::new(),
            metadata: HashMap::new(),
        }
    }
}

/// Retry policy for node execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub backoff_ms: u64,
    pub backoff_multiplier: f64,
    pub max_backoff_ms: u64,
    pub retry_on: Vec<String>, // Error types to retry on
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            backoff_ms: 1000,
            backoff_multiplier: 2.0,
            max_backoff_ms: 30_000,
            retry_on: vec!["timeout".to_string(), "network_error".to_string()],
        }
    }
}

/// Node port (input or output)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodePort {
    pub id: String,
    pub name: String,
    pub port_type: PortType,
    pub required: bool,
    pub schema: Option<serde_json::Value>,
    pub default_value: Option<serde_json::Value>,
    pub description: Option<String>,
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
    /// Custom type identifier
    Custom,
}

/// Position in visual editor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

/// Built-in node types with their configurations
pub mod builtin {
    use super::*;

    /// Create a start node
    pub fn start_node(id: String, name: String) -> Node {
        Node {
            id,
            node_type: NodeType::Start,
            name,
            config: NodeConfig::default(),
            position: Position { x: 100.0, y: 100.0 },
            inputs: vec![],
            outputs: vec![NodePort {
                id: "output".to_string(),
                name: "Output".to_string(),
                port_type: PortType::Any,
                required: false,
                schema: None,
                default_value: None,
                description: Some("Workflow input".to_string()),
            }],
        }
    }

    /// Create an end node
    pub fn end_node(id: String, name: String) -> Node {
        Node {
            id,
            node_type: NodeType::End,
            name,
            config: NodeConfig::default(),
            position: Position { x: 500.0, y: 100.0 },
            inputs: vec![NodePort {
                id: "input".to_string(),
                name: "Input".to_string(),
                port_type: PortType::Any,
                required: true,
                schema: None,
                default_value: None,
                description: Some("Workflow output".to_string()),
            }],
            outputs: vec![],
        }
    }

    /// Create a task node
    pub fn task_node(id: String, name: String, executor: String) -> Node {
        Node {
            id,
            node_type: NodeType::Task,
            name,
            config: NodeConfig {
                executor: Some(executor),
                ..Default::default()
            },
            position: Position { x: 300.0, y: 100.0 },
            inputs: vec![NodePort {
                id: "input".to_string(),
                name: "Input".to_string(),
                port_type: PortType::Any,
                required: false,
                schema: None,
                default_value: None,
                description: None,
            }],
            outputs: vec![NodePort {
                id: "output".to_string(),
                name: "Output".to_string(),
                port_type: PortType::Any,
                required: false,
                schema: None,
                default_value: None,
                description: None,
            }],
        }
    }

    /// Create a condition node
    pub fn condition_node(id: String, name: String, expression: String) -> Node {
        let mut params = HashMap::new();
        params.insert("expression".to_string(), serde_json::Value::String(expression));
        
        Node {
            id,
            node_type: NodeType::Condition,
            name,
            config: NodeConfig {
                parameters: params,
                ..Default::default()
            },
            position: Position { x: 300.0, y: 100.0 },
            inputs: vec![NodePort {
                id: "input".to_string(),
                name: "Input".to_string(),
                port_type: PortType::Any,
                required: true,
                schema: None,
                default_value: None,
                description: None,
            }],
            outputs: vec![
                NodePort {
                    id: "true".to_string(),
                    name: "True".to_string(),
                    port_type: PortType::Any,
                    required: false,
                    schema: None,
                    default_value: None,
                    description: Some("Condition is true".to_string()),
                },
                NodePort {
                    id: "false".to_string(),
                    name: "False".to_string(),
                    port_type: PortType::Any,
                    required: false,
                    schema: None,
                    default_value: None,
                    description: Some("Condition is false".to_string()),
                },
            ],
        }
    }
}