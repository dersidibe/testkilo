//! Workflow Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkflowExecutionId, WorkflowId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Workflow entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Workflow {
    pub id: WorkflowId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub trigger: WorkflowTrigger,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
    pub variables: HashMap<String, WorkflowVariable>,
    pub configuration: WorkflowConfiguration,
    pub permissions: WorkflowPermissions,
    pub is_enabled: bool,
    pub version: u32,
    pub tags: Vec<String>,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Workflow {
    pub fn new(workspace_id: WorkspaceId, name: String, created_by: EntityId) -> Self {
        let now = Utc::now();
        Self {
            id: WorkflowId::new(),
            workspace_id,
            name,
            description: None,
            trigger: WorkflowTrigger::Manual,
            nodes: Vec::new(),
            edges: Vec::new(),
            variables: HashMap::new(),
            configuration: WorkflowConfiguration::default(),
            permissions: WorkflowPermissions::default(),
            is_enabled: true,
            version: 1,
            tags: Vec::new(),
            created_by,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }
}

/// Workflow trigger
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum WorkflowTrigger {
    Manual,
    Scheduled { cron: String, timezone: String },
    TaskCreated { project_id: Option<EntityId> },
    TaskUpdated { project_id: Option<EntityId> },
    TaskCompleted { project_id: Option<EntityId> },
    ProjectStatusChanged { project_id: Option<EntityId> },
    DocumentCreated { project_id: Option<EntityId> },
    DocumentPublished { project_id: Option<EntityId> },
    AgentExecutionCompleted { agent_id: Option<EntityId> },
    WorkflowCompleted { workflow_id: Option<EntityId> },
    Webhook { path: String, secret: Option<String> },
    Custom { event_type: String },
}

/// Workflow node
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowNode {
    pub id: EntityId,
    pub node_type: WorkflowNodeType,
    pub name: String,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub position: WorkflowPosition,
    pub configuration: serde_json::Value,
    pub retry_policy: NodeRetryPolicy,
    pub timeout_seconds: Option<u32>,
    pub is_enabled: bool,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Workflow node type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowNodeType {
    Start,
    End,
    Condition,
    Action,
    Delay,
    Agent,
    Notification,
    HttpRequest,
    Approval,
    Parallel,
    Loop,
    SubWorkflow,
    Custom,
}

/// Workflow position
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct WorkflowPosition {
    pub x: f64,
    pub y: f64,
}

/// Workflow edge
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowEdge {
    pub id: EntityId,
    pub source_node_id: EntityId,
    pub source_handle: Option<String>,
    pub target_node_id: EntityId,
    pub target_handle: Option<String>,
    pub condition: Option<String>,
    pub label: Option<String>,
    pub style: Option<WorkflowEdgeStyle>,
}

/// Workflow edge style
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowEdgeStyle {
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub stroke_dasharray: Option<String>,
    pub animated: bool,
}

/// Workflow variable
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowVariable {
    pub name: String,
    pub variable_type: WorkflowVariableType,
    pub default_value: Option<serde_json::Value>,
    pub description: Option<String>,
    pub is_required: bool,
    pub is_secret: bool,
    pub validation: Option<String>,
}

/// Workflow variable type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowVariableType {
    String,
    Number,
    Integer,
    Boolean,
    Object,
    Array,
    Date,
    DateTime,
    Json,
    Secret,
}

/// Workflow configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct WorkflowConfiguration {
    pub max_concurrent_executions: u32,
    pub default_timeout_seconds: u32,
    pub enable_persistence: bool,
    pub enable_recovery: bool,
    pub max_execution_history: u32,
    pub cleanup_after_days: u32,
}

/// Workflow permissions
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct WorkflowPermissions {
    pub can_execute: Vec<EntityId>,
    pub can_view: Vec<EntityId>,
    pub can_edit: Vec<EntityId>,
    pub can_delete: Vec<EntityId>,
    pub can_manage_permissions: Vec<EntityId>,
}

/// Node retry policy
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct NodeRetryPolicy {
    pub max_retries: u32,
    pub base_delay_seconds: u32,
    pub max_delay_seconds: u32,
    pub retry_on_errors: Vec<String>,
    pub backoff_multiplier: f64,
}

/// Workflow execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowExecution {
    pub id: WorkflowExecutionId,
    pub workflow_id: WorkflowId,
    pub workspace_id: WorkspaceId,
    pub trigger: WorkflowTrigger,
    pub input_variables: HashMap<String, serde_json::Value>,
    pub output_variables: HashMap<String, serde_json::Value>,
    pub status: WorkflowExecutionStatus,
    pub current_node_ids: Vec<EntityId>,
    pub completed_node_ids: Vec<EntityId>,
    pub failed_node_ids: Vec<EntityId>,
    pub node_executions: Vec<WorkflowNodeExecution>,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Workflow execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowExecutionStatus {
    Created,
    Validating,
    Running,
    Paused,
    AwaitingApproval,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
}
impl std::fmt::Display for WorkflowExecutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorkflowExecutionStatus::Created => write!(f, "created"),
            WorkflowExecutionStatus::Validating => write!(f, "validating"),
            WorkflowExecutionStatus::Running => write!(f, "running"),
            WorkflowExecutionStatus::Paused => write!(f, "paused"),
            WorkflowExecutionStatus::AwaitingApproval => write!(f, "awaiting_approval"),
            WorkflowExecutionStatus::Completed => write!(f, "completed"),
            WorkflowExecutionStatus::Failed => write!(f, "failed"),
            WorkflowExecutionStatus::Cancelled => write!(f, "cancelled"),
            WorkflowExecutionStatus::TimedOut => write!(f, "timed_out"),
        }
    }
}

/// Workflow node execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowNodeExecution {
    pub id: EntityId,
    pub execution_id: WorkflowExecutionId,
    pub node_id: EntityId,
    pub node_type: WorkflowNodeType,
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub status: NodeExecutionStatus,
    pub error: Option<String>,
    pub retry_count: u32,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Node execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Skipped,
    Cancelled,
    AwaitingApproval,
}

/// Workflow approval
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkflowApproval {
    pub id: EntityId,
    pub execution_id: WorkflowExecutionId,
    pub node_id: EntityId,
    pub title: String,
    pub description: Option<String>,
    pub requested_by: EntityId,
    pub approvers: Vec<EntityId>,
    pub required_approvals: u32,
    pub current_approvals: u32,
    pub status: ApprovalStatus,
    pub decided_at: Option<DateTime<Utc>>,
    pub decided_by: Option<EntityId>,
    pub decision: Option<ApprovalDecision>,
    pub created_at: DateTime<Utc>,
}

/// Approval status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
    Expired,
}

/// Approval decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalDecision {
    pub approved: bool,
    pub reason: Option<String>,
    pub decided_by: EntityId,
    pub decided_at: DateTime<Utc>,
}