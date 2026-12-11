//! Agent execution engine

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Execution context for an agent run
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub execution_id: Uuid,
    pub agent_id: Uuid,
    pub conversation_id: Option<Uuid>,
    pub input: serde_json::Value,
    pub variables: HashMap<String, serde_json::Value>,
    pub tool_results: Vec<ToolExecutionResult>,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub limits: ExecutionLimits,
}

/// Execution resource limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionLimits {
    pub max_tokens: u32,
    pub max_tool_calls: u32,
    pub max_duration_ms: u64,
    pub max_memory_mb: u32,
}

impl Default for ExecutionLimits {
    fn default() -> Self {
        Self {
            max_tokens: 32768,
            max_tool_calls: 50,
            max_duration_ms: 300_000,
            max_memory_mb: 512,
        }
    }
}

/// Result of a tool execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecutionResult {
    pub tool_name: String,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub success: bool,
    pub error: Option<String>,
    pub duration_ms: u64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Execution engine for running agents
#[derive(Debug)]
pub struct ExecutionEngine {
    // TODO: Add actual execution engine
    active_executions: Arc<RwLock<HashMap<Uuid, ExecutionContext>>>,
}

impl ExecutionEngine {
    pub fn new() -> Self {
        Self {
            active_executions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn start_execution(&self, context: ExecutionContext) -> KoreosResult<Uuid> {
        let execution_id = context.execution_id;
        self.active_executions.write().await.insert(execution_id, context);
        Ok(execution_id)
    }

    pub async fn get_execution(&self, execution_id: Uuid) -> Option<ExecutionContext> {
        self.active_executions.read().await.get(&execution_id).cloned()
    }

    pub async fn update_execution<F>(&self, execution_id: Uuid, f: F) -> KoreosResult<()>
    where
        F: FnOnce(&mut ExecutionContext),
    {
        let mut executions = self.active_executions.write().await;
        if let Some(context) = executions.get_mut(&execution_id) {
            f(context);
            Ok(())
        } else {
            Err(KoreosError::ExecutionNotFound { id: execution_id })
        }
    }

    pub async fn complete_execution(&self, execution_id: Uuid) -> KoreosResult<ExecutionContext> {
        self.active_executions.write().await.remove(&execution_id)
            .ok_or(KoreosError::ExecutionNotFound { id: execution_id })
    }

    pub async fn list_executions(&self) -> Vec<ExecutionContext> {
        self.active_executions.read().await.values().cloned().collect()
    }
}

impl Default for ExecutionEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Execution status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Running,
    WaitingForTool,
    WaitingForApproval,
    Completed,
    Failed,
    Cancelled,
}