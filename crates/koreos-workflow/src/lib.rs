//! KoreOS Workflow - Visual workflow engine
//!
//! This crate provides the workflow engine for KoreOS,
//! including visual workflow definitions, execution, and triggers.

pub mod definition;
pub mod engine;
pub mod execution;
pub mod trigger;
pub mod node;

pub use definition::{Workflow, WorkflowVersion, WorkflowMetadata};
pub use engine::WorkflowEngine;
pub use execution::{ExecutionContext, ExecutionState, NodeExecution};
pub use trigger::{Trigger, TriggerType, TriggerConfig};
pub use node::{Node, NodeType, NodeConfig, NodePort};

/// Re-export common types
pub use koreos_common::{KoreosError, KoreosResult};
pub use koreos_domain::*;