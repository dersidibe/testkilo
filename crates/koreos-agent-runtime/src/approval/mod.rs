//! Human-in-the-loop approval system

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{oneshot, RwLock};
use uuid::Uuid;

/// Approval request sent to human
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
    pub reason: String,
    pub risk_level: RiskLevel,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
}

/// Risk level of an action requiring approval
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Human response to approval request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalResponse {
    pub request_id: Uuid,
    pub decision: ApprovalDecision,
    pub reason: Option<String>,
    pub responded_at: chrono::DateTime<chrono::Utc>,
    pub responded_by: String,
}

/// Approval decision
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approve,
    ApproveOnce,
    Deny,
    DenyAlways,
    Defer,
}

/// Approval gate for managing human approvals
#[derive(Debug)]
pub struct ApprovalGate {
    pending: Arc<RwLock<std::collections::HashMap<Uuid, PendingApproval>>>,
    policies: Arc<RwLock<Vec<ApprovalPolicy>>>,
}

struct PendingApproval {
    request: ApprovalRequest,
    responder: oneshot::Sender<ApprovalResponse>,
}

impl ApprovalGate {
    pub fn new() -> Self {
        Self {
            pending: Arc::new(RwLock::new(std::collections::HashMap::new())),
            policies: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Request approval for an action
    pub async fn request(&self, request: ApprovalRequest) -> KoreosResult<ApprovalResponse> {
        // Check policies first
        if let Some(auto_decision) = self.check_policies(&request).await {
            return Ok(ApprovalResponse {
                request_id: request.id,
                decision: auto_decision,
                reason: Some("Auto-approved by policy".to_string()),
                responded_at: chrono::Utc::now(),
                responded_by: "policy".to_string(),
            });
        }

        let (tx, rx) = oneshot::channel();
        self.pending.write().await.insert(
            request.id,
            PendingApproval {
                request: request.clone(),
                responder: tx,
            },
        );

        // Wait for response with timeout
        let timeout = request.expires_at.map(|exp| exp.signed_duration_since(chrono::Utc::now())).unwrap_or(chrono::Duration::minutes(5));
        
        match tokio::time::timeout(timeout.to_std().unwrap_or(std::time::Duration::from_secs(300)), rx).await {
            Ok(Ok(response)) => {
                self.pending.write().await.remove(&request.id);
                Ok(response)
            }
            Ok(Err(_)) => {
                self.pending.write().await.remove(&request.id);
                Err(KoreosError::ApprovalChannelClosed)
            }
            Err(_) => {
                self.pending.write().await.remove(&request.id);
                Ok(ApprovalResponse {
                    request_id: request.id,
                    decision: ApprovalDecision::Defer,
                    reason: Some("Approval request timed out".to_string()),
                    responded_at: chrono::Utc::now(),
                    responded_by: "system".to_string(),
                })
            }
        }
    }

    /// Respond to a pending approval request
    pub async fn respond(&self, response: ApprovalResponse) -> KoreosResult<()> {
        if let Some(pending) = self.pending.write().await.remove(&response.request_id) {
            let _ = pending.responder.send(response);
            Ok(())
        } else {
            Err(KoreosError::ApprovalRequestNotFound { id: response.request_id })
        }
    }

    /// Get all pending approval requests
    pub async fn pending_requests(&self) -> Vec<ApprovalRequest> {
        self.pending.read().await.values().map(|p| p.request.clone()).collect()
    }

    /// Add an approval policy
    pub async fn add_policy(&self, policy: ApprovalPolicy) {
        self.policies.write().await.push(policy);
    }

    /// Check if any policy auto-approves/denies the request
    async fn check_policies(&self, request: &ApprovalRequest) -> Option<ApprovalDecision> {
        for policy in self.policies.read().await.iter() {
            if policy.matches(request) {
                return Some(policy.decision);
            }
        }
        None
    }
}

impl Default for ApprovalGate {
    fn default() -> Self {
        Self::new()
    }
}

/// Policy for automatic approval decisions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalPolicy {
    pub id: Uuid,
    pub name: String,
    pub tool_pattern: String, // glob pattern
    pub risk_levels: Vec<RiskLevel>,
    pub decision: ApprovalDecision,
    pub conditions: Vec<PolicyCondition>,
}

/// Condition for approval policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyCondition {
    pub field: String,
    pub operator: PolicyOperator,
    pub value: serde_json::Value,
}

/// Policy condition operators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    GreaterThan,
    LessThan,
    In,
    NotIn,
}

impl ApprovalPolicy {
    pub fn matches(&self, request: &ApprovalRequest) -> bool {
        // Check tool pattern
        if !glob_match(&self.tool_pattern, &request.tool_name) {
            return false;
        }

        // Check risk level
        if !self.risk_levels.is_empty() && !self.risk_levels.contains(&request.risk_level) {
            return false;
        }

        // Check conditions
        for condition in &self.conditions {
            if !condition.evaluate(request) {
                return false;
            }
        }

        true
    }
}

impl PolicyCondition {
    fn evaluate(&self, request: &ApprovalRequest) -> bool {
        let value = self.get_field_value(request);
        match self.operator {
            PolicyOperator::Equals => value == self.value,
            PolicyOperator::NotEquals => value != self.value,
            PolicyOperator::Contains => {
                if let (serde_json::Value::String(haystack), serde_json::Value::String(needle)) = (&value, &self.value) {
                    haystack.contains(needle)
                } else {
                    false
                }
            }
            PolicyOperator::NotContains => {
                if let (serde_json::Value::String(haystack), serde_json::Value::String(needle)) = (&value, &self.value) {
                    !haystack.contains(needle)
                } else {
                    true
                }
            }
            PolicyOperator::GreaterThan => {
                if let (serde_json::Value::Number(a), serde_json::Value::Number(b)) = (&value, &self.value) {
                    a.as_f64().unwrap_or(0.0) > b.as_f64().unwrap_or(0.0)
                } else {
                    false
                }
            }
            PolicyOperator::LessThan => {
                if let (serde_json::Value::Number(a), serde_json::Value::Number(b)) = (&value, &self.value) {
                    a.as_f64().unwrap_or(0.0) < b.as_f64().unwrap_or(0.0)
                } else {
                    false
                }
            }
            PolicyOperator::In => {
                if let serde_json::Value::Array(arr) = &self.value {
                    arr.contains(&value)
                } else {
                    false
                }
            }
            PolicyOperator::NotIn => {
                if let serde_json::Value::Array(arr) = &self.value {
                    !arr.contains(&value)
                } else {
                    true
                }
            }
        }
    }

    fn get_field_value(&self, request: &ApprovalRequest) -> serde_json::Value {
        match self.field.as_str() {
            "tool_name" => serde_json::Value::String(request.tool_name.clone()),
            "risk_level" => serde_json::Value::String(format!("{:?}", request.risk_level)),
            _ => request.tool_input.get(&self.field).cloned().unwrap_or(serde_json::Value::Null),
        }
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    // Simple glob matching - * matches anything
    if pattern == "*" {
        return true;
    }
    if pattern.ends_with('*') {
        return text.starts_with(&pattern[..pattern.len()-1]);
    }
    if pattern.starts_with('*') {
        return text.ends_with(&pattern[1..]);
    }
    pattern == text
}