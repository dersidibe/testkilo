//! Agent Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{AgentId, EntityId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Agent entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Agent {
    pub id: AgentId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub instructions: String,
    pub role: AgentRole,
    pub model_config: AgentModelConfig,
    pub execution_mode: AgentExecutionMode,
    pub enabled_tools: Vec<String>,
    pub permissions: AgentPermissions,
    pub resource_limits: AgentResourceLimits,
    pub timeout_seconds: u32,
    pub retry_policy: AgentRetryPolicy,
    pub is_enabled: bool,
    pub is_system: bool,
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

impl Agent {
    pub fn new(
        workspace_id: WorkspaceId,
        name: String,
        instructions: String,
        role: AgentRole,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: AgentId::new(),
            workspace_id,
            name,
            description: None,
            instructions,
            role,
            model_config: AgentModelConfig::default(),
            execution_mode: AgentExecutionMode::Local,
            enabled_tools: Vec::new(),
            permissions: AgentPermissions::default(),
            resource_limits: AgentResourceLimits::default(),
            timeout_seconds: 300,
            retry_policy: AgentRetryPolicy::default(),
            is_enabled: true,
            is_system: false,
            tags: Vec::new(),
            custom_fields: HashMap::new(),
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }
}

/// Agent role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRole {
    Assistant,
    Researcher,
    Analyst,
    Writer,
    Coder,
    Reviewer,
    Planner,
    Executor,
    Coordinator,
    Custom,
}
impl std::fmt::Display for AgentRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentRole::Assistant => write!(f, "assistant"),
            AgentRole::Researcher => write!(f, "researcher"),
            AgentRole::Analyst => write!(f, "analyst"),
            AgentRole::Writer => write!(f, "writer"),
            AgentRole::Coder => write!(f, "coder"),
            AgentRole::Reviewer => write!(f, "reviewer"),
            AgentRole::Planner => write!(f, "planner"),
            AgentRole::Executor => write!(f, "executor"),
            AgentRole::Coordinator => write!(f, "coordinator"),
            AgentRole::Custom => write!(f, "custom"),
        }
    }
}

/// Agent execution mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentExecutionMode {
    Local,
    Remote,
    Hybrid,
}
impl std::fmt::Display for AgentExecutionMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AgentExecutionMode::Local => write!(f, "local"),
            AgentExecutionMode::Remote => write!(f, "remote"),
            AgentExecutionMode::Hybrid => write!(f, "hybrid"),
        }
    }
}

/// Agent model configuration
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct AgentModelConfig {
    pub provider: String,
    pub model: String,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub top_p: Option<f32>,
    pub frequency_penalty: Option<f32>,
    pub presence_penalty: Option<f32>,
    pub stop_sequences: Vec<String>,
    pub custom_params: HashMap<String, serde_json::Value>,
}

/// Agent permissions
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct AgentPermissions {
    pub can_read_tasks: bool,
    pub can_write_tasks: bool,
    pub can_delete_tasks: bool,
    pub can_read_projects: bool,
    pub can_write_projects: bool,
    pub can_read_knowledge: bool,
    pub can_write_knowledge: bool,
    pub can_read_documents: bool,
    pub can_write_documents: bool,
    pub can_execute_workflows: bool,
    pub can_manage_agents: bool,
    pub can_access_integrations: bool,
    pub can_send_notifications: bool,
    pub can_access_web: bool,
    pub can_execute_code: bool,
    pub can_access_filesystem: bool,
    pub custom_permissions: HashMap<String, bool>,
}

/// Agent resource limits
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct AgentResourceLimits {
    pub max_tokens_per_execution: Option<u32>,
    pub max_executions_per_hour: Option<u32>,
    pub max_concurrent_executions: Option<u32>,
    pub max_tool_calls_per_execution: Option<u32>,
    pub max_memory_mb: Option<u32>,
    pub max_cpu_seconds: Option<u32>,
}

/// Agent retry policy
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct AgentRetryPolicy {
    pub max_retries: u32,
    pub base_delay_seconds: u32,
    pub max_delay_seconds: u32,
    pub retry_on_errors: Vec<String>,
}

/// Agent execution
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AgentExecution {
    pub id: EntityId,
    pub agent_id: AgentId,
    pub workspace_id: WorkspaceId,
    pub trigger: ExecutionTrigger,
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub status: ExecutionStatus,
    pub error: Option<String>,
    pub tool_invocations: Vec<AgentToolInvocation>,
    pub approval_requests: Vec<AgentApprovalRequest>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
    pub token_usage: Option<TokenUsage>,
    pub cost_usd: Option<f64>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Execution trigger
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum ExecutionTrigger {
    Manual { user_id: EntityId },
    Scheduled { schedule_id: EntityId },
    Event { event_type: String, event_id: EntityId },
    Webhook { webhook_id: EntityId },
    Agent { parent_execution_id: EntityId },
    Workflow { workflow_execution_id: EntityId },
}

/// Execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Created,
    Validating,
    Queued,
    Running,
    AwaitingApproval,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
}

/// Agent tool invocation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AgentToolInvocation {
    pub id: EntityId,
    pub execution_id: EntityId,
    pub tool_name: String,
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub status: ToolInvocationStatus,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<u64>,
}

/// Tool invocation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolInvocationStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
    AwaitingApproval,
}

/// Agent approval request
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AgentApprovalRequest {
    pub id: EntityId,
    pub execution_id: EntityId,
    pub tool_invocation_id: Option<EntityId>,
    pub action: String,
    pub reason: String,
    pub risk_level: ApprovalRiskLevel,
    pub requested_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub resolved_by: Option<EntityId>,
    pub resolution: Option<ApprovalResolution>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Approval risk level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Approval resolution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalResolution {
    Approved,
    Denied,
    Cancelled,
    Expired,
}

/// Token usage
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}