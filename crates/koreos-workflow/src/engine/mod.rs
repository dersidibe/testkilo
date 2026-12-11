//! Workflow execution engine

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Workflow engine for executing workflows
#[derive(Debug)]
pub struct WorkflowEngine {
    workflows: Arc<RwLock<HashMap<Uuid, crate::definition::Workflow>>>,
    executions: Arc<RwLock<HashMap<Uuid, ExecutionState>>>,
    node_executors: Arc<RwLock<HashMap<String, Box<dyn NodeExecutor>>>>,
}

impl WorkflowEngine {
    pub fn new() -> Self {
        Self {
            workflows: Arc::new(RwLock::new(HashMap::new())),
            executions: Arc::new(RwLock::new(HashMap::new())),
            node_executors: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a workflow
    pub async fn register_workflow(&self, workflow: crate::definition::Workflow) -> KoreosResult<()> {
        let id = workflow.id;
        self.workflows.write().await.insert(id, workflow);
        Ok(())
    }

    /// Get a workflow by ID
    pub async fn get_workflow(&self, id: Uuid) -> Option<crate::definition::Workflow> {
        self.workflows.read().await.get(&id).cloned()
    }

    /// List all workflows
    pub async fn list_workflows(&self) -> Vec<crate::definition::Workflow> {
        self.workflows.read().await.values().cloned().collect()
    }

    /// Register a node executor
    pub async fn register_executor(&self, node_type: String, executor: Box<dyn NodeExecutor>) {
        self.node_executors.write().await.insert(node_type, executor);
    }

    /// Execute a workflow
    pub async fn execute(&self, workflow_id: Uuid, input: serde_json::Value, triggered_by: Uuid) -> KoreosResult<ExecutionState> {
        let workflow = self.get_workflow(workflow_id).await
            .ok_or(KoreosError::WorkflowNotFound { id: workflow_id })?;

        let execution_id = Uuid::new_v4();
        let execution = ExecutionState::new(execution_id, workflow_id, input, triggered_by);
        
        self.executions.write().await.insert(execution_id, execution.clone());
        
        // Start execution in background
        let engine = self.clone();
        tokio::spawn(async move {
            if let Err(e) = engine.run_execution(execution_id).await {
                tracing::error!("Workflow execution failed: {}", e);
            }
        });

        Ok(execution)
    }

    /// Get execution state
    pub async fn get_execution(&self, execution_id: Uuid) -> Option<ExecutionState> {
        self.executions.read().await.get(&execution_id).cloned()
    }

    /// List executions for a workflow
    pub async fn list_executions(&self, workflow_id: Uuid) -> Vec<ExecutionState> {
        self.executions.read().await
            .values()
            .filter(|e| e.workflow_id == workflow_id)
            .cloned()
            .collect()
    }

    /// Cancel an execution
    pub async fn cancel_execution(&self, execution_id: Uuid) -> KoreosResult<()> {
        let mut executions = self.executions.write().await;
        if let Some(execution) = executions.get_mut(&execution_id) {
            execution.status = ExecutionStatus::Cancelled;
            Ok(())
        } else {
            Err(KoreosError::ExecutionNotFound { id: execution_id })
        }
    }

    async fn run_execution(&self, execution_id: Uuid) -> KoreosResult<()> {
        // TODO: Implement actual workflow execution logic
        // This would:
        // 1. Build execution graph from workflow
        // 2. Execute nodes in topological order
        // 3. Handle parallel execution
        // 4. Manage state and checkpoints
        // 5. Handle errors and retries
        Ok(())
    }
}

impl Clone for WorkflowEngine {
    fn clone(&self) -> Self {
        Self {
            workflows: self.workflows.clone(),
            executions: self.executions.clone(),
            node_executors: self.node_executors.clone(),
        }
    }
}

impl Default for WorkflowEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for executing workflow nodes
#[async_trait::async_trait]
pub trait NodeExecutor: Send + Sync {
    fn node_type(&self) -> &str;
    async fn execute(&self, node: &crate::definition::NodeDefinition, input: serde_json::Value, context: &ExecutionContext) -> KoreosResult<serde_json::Value>;
}

/// Execution context for node execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionContext {
    pub execution_id: Uuid,
    pub workflow_id: Uuid,
    pub variables: HashMap<String, serde_json::Value>,
    pub node_outputs: HashMap<String, serde_json::Value>,
    pub started_at: chrono::DateTime<chrono::Utc>,
}