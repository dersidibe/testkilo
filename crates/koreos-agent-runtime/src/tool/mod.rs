//! Tool trait and built-in tools

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Tool input
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInput {
    pub tool_name: String,
    pub parameters: serde_json::Value,
    pub context: HashMap<String, serde_json::Value>,
}

/// Tool output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolOutput {
    pub tool_name: String,
    pub result: serde_json::Value,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub output: Option<ToolOutput>,
    pub error: Option<String>,
    pub duration_ms: u64,
}

/// Tool trait for implementing custom tools
#[async_trait::async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn input_schema(&self) -> serde_json::Value;
    fn output_schema(&self) -> serde_json::Value;
    fn requires_approval(&self) -> bool { false }
    fn risk_level(&self) -> ToolRiskLevel { ToolRiskLevel::Safe }
    
    async fn execute(&self, input: ToolInput) -> KoreosResult<ToolResult>;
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

/// Built-in tool implementations
pub mod builtin {
    use super::*;
    use async_trait::async_trait;

    /// File read tool
    pub struct ReadFileTool;

    #[async_trait]
    impl Tool for ReadFileTool {
        fn name(&self) -> &str { "read_file" }
        fn description(&self) -> &str { "Read contents of a file" }
        fn input_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path to read" }
                },
                "required": ["path"]
            })
        }
        fn output_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "content": { "type": "string" },
                    "size": { "type": "integer" }
                }
            })
        }
        fn risk_level(&self) -> ToolRiskLevel { ToolRiskLevel::Low }

        async fn execute(&self, input: ToolInput) -> KoreosResult<ToolResult> {
            let path = input.parameters.get("path")
                .and_then(|v| v.as_str())
                .ok_or(KoreosError::InvalidToolInput { tool: self.name().to_string() })?;
            
            match tokio::fs::read_to_string(path).await {
                Ok(content) => Ok(ToolResult {
                    success: true,
                    output: Some(ToolOutput {
                        tool_name: self.name().to_string(),
                        result: serde_json::json!({ "content": content, "size": content.len() }),
                        metadata: HashMap::new(),
                    }),
                    error: None,
                    duration_ms: 0,
                }),
                Err(e) => Ok(ToolResult {
                    success: false,
                    output: None,
                    error: Some(e.to_string()),
                    duration_ms: 0,
                }),
            }
        }
    }

    /// File write tool
    pub struct WriteFileTool;

    #[async_trait]
    impl Tool for WriteFileTool {
        fn name(&self) -> &str { "write_file" }
        fn description(&self) -> &str { "Write content to a file" }
        fn input_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "File path to write" },
                    "content": { "type": "string", "description": "Content to write" }
                },
                "required": ["path", "content"]
            })
        }
        fn output_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "bytes_written": { "type": "integer" }
                }
            })
        }
        fn risk_level(&self) -> ToolRiskLevel { ToolRiskLevel::Medium }
        fn requires_approval(&self) -> bool { true }

        async fn execute(&self, input: ToolInput) -> KoreosResult<ToolResult> {
            let path = input.parameters.get("path")
                .and_then(|v| v.as_str())
                .ok_or(KoreosError::InvalidToolInput { tool: self.name().to_string() })?;
            let content = input.parameters.get("content")
                .and_then(|v| v.as_str())
                .ok_or(KoreosError::InvalidToolInput { tool: self.name().to_string() })?;
            
            match tokio::fs::write(path, content).await {
                Ok(_) => Ok(ToolResult {
                    success: true,
                    output: Some(ToolOutput {
                        tool_name: self.name().to_string(),
                        result: serde_json::json!({ "bytes_written": content.len() }),
                        metadata: HashMap::new(),
                    }),
                    error: None,
                    duration_ms: 0,
                }),
                Err(e) => Ok(ToolResult {
                    success: false,
                    output: None,
                    error: Some(e.to_string()),
                    duration_ms: 0,
                }),
            }
        }
    }

    /// HTTP request tool
    pub struct HttpRequestTool;

    #[async_trait]
    impl Tool for HttpRequestTool {
        fn name(&self) -> &str { "http_request" }
        fn description(&self) -> &str { "Make an HTTP request" }
        fn input_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "method": { "type": "string", "enum": ["GET", "POST", "PUT", "DELETE", "PATCH"] },
                    "url": { "type": "string", "format": "uri" },
                    "headers": { "type": "object", "additionalProperties": { "type": "string" } },
                    "body": { "type": "string" }
                },
                "required": ["method", "url"]
            })
        }
        fn output_schema(&self) -> serde_json::Value {
            serde_json::json!({
                "type": "object",
                "properties": {
                    "status": { "type": "integer" },
                    "headers": { "type": "object" },
                    "body": { "type": "string" }
                }
            })
        }
        fn risk_level(&self) -> ToolRiskLevel { ToolRiskLevel::Medium }
        fn requires_approval(&self) -> bool { true }

        async fn execute(&self, input: ToolInput) -> KoreosResult<ToolResult> {
            // Placeholder - would use reqwest in real implementation
            Ok(ToolResult {
                success: false,
                output: None,
                error: Some("Not implemented".to_string()),
                duration_ms: 0,
            })
        }
    }
}