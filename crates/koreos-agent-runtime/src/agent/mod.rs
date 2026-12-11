//! Agent definitions and state management

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Agent configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub model: String,
    pub system_prompt: String,
    pub tools: Vec<String>,
    pub capabilities: Vec<String>,
    pub limits: AgentLimits,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Resource limits for an agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentLimits {
    pub max_tokens: u32,
    pub max_tool_calls: u32,
    pub max_execution_time_ms: u64,
    pub max_memory_mb: u32,
    pub max_concurrent_executions: u32,
}

impl Default for AgentLimits {
    fn default() -> Self {
        Self {
            max_tokens: 32768,
            max_tool_calls: 50,
            max_execution_time_ms: 300_000,
            max_memory_mb: 512,
            max_concurrent_executions: 3,
        }
    }
}

/// Current state of an agent
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Idle,
    Initializing,
    Running,
    WaitingForApproval,
    WaitingForTool,
    Completed,
    Failed,
    Terminated,
}

/// Agent runtime instance
#[derive(Debug)]
pub struct Agent {
    pub config: AgentConfig,
    pub state: std::sync::Arc<tokio::sync::RwLock<AgentState>>,
    pub context: std::sync::Arc<tokio::sync::RwLock<AgentContext>>,
}

/// Agent execution context
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AgentContext {
    pub conversation_id: Option<Uuid>,
    pub variables: HashMap<String, serde_json::Value>,
    pub tool_results: Vec<ToolResult>,
    pub token_usage: TokenUsage,
}

/// Token usage tracking
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_name: String,
    pub input: serde_json::Value,
    pub output: serde_json::Value,
    pub success: bool,
    pub error: Option<String>,
    pub duration_ms: u64,
}

impl Agent {
    pub fn new(config: AgentConfig) -> Self {
        Self {
            config,
            state: std::sync::Arc::new(tokio::sync::RwLock::new(AgentState::Idle)),
            context: std::sync::Arc::new(tokio::sync::RwLock::new(AgentContext::default())),
        }
    }

    pub async fn get_state(&self) -> AgentState {
        *self.state.read().await
    }

    pub async fn set_state(&self, state: AgentState) {
        *self.state.write().await = state;
    }

    pub async fn get_context(&self) -> AgentContext {
        self.context.read().await.clone()
    }

    pub async fn update_context<F>(&self, f: F)
    where
        F: FnOnce(&mut AgentContext),
    {
        f(&mut *self.context.write().await);
    }
}