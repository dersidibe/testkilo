//! KoreOS Agent Runtime - AI Agent platform
//!
//! This crate provides the runtime for AI agents, including
//! tool registry, execution engine, and human-in-the-loop approvals.

pub mod agent;
pub mod approval;
pub mod execution;
pub mod registry;
pub mod sandbox;
pub mod tool;

pub use agent::{Agent, AgentConfig, AgentState};
pub use approval::{ApprovalGate, ApprovalRequest, ApprovalResponse};
pub use execution::{ExecutionContext, ExecutionEngine};
pub use registry::{ToolRegistry, ToolSpec};
pub use sandbox::{Sandbox, SandboxConfig, SandboxLimits};
pub use tool::{Tool, ToolInput, ToolOutput, ToolResult};

/// Re-export common types
pub use koreos_common::{KoreosError, KoreosResult};
pub use koreos_domain::*;