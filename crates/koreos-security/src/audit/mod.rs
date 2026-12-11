//! Audit logging system

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Audit logger for security events
#[derive(Debug)]
pub struct AuditLogger {
    events: Arc<RwLock<Vec<AuditEvent>>>,
    config: AuditConfig,
}

impl AuditLogger {
    pub fn new(config: AuditConfig) -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
            config,
        }
    }

    /// Log an audit event
    pub async fn log(&self, event: AuditEvent) -> KoreosResult<()> {
        // Check if we should log this level
        if event.level < self.config.min_level {
            return Ok(());
        }

        let mut events = self.events.write().await;
        events.push(event);

        // Trim if over max size
        if events.len() > self.config.max_events {
            let drain_count = events.len() - self.config.max_events;
            events.drain(0..drain_count);
        }

        Ok(())
    }

    /// Query audit events
    pub async fn query(&self, filter: AuditFilter) -> Vec<AuditEvent> {
        let events = self.events.read().await;
        events.iter()
            .filter(|e| filter.matches(e))
            .cloned()
            .collect()
    }

    /// Get recent events
    pub async fn recent(&self, limit: usize) -> Vec<AuditEvent> {
        let events = self.events.read().await;
        events.iter().rev().take(limit).cloned().collect()
    }

    /// Export events for compliance
    pub async fn export(&self, filter: AuditFilter) -> KoreosResult<String> {
        let events = self.query(filter).await;
        serde_json::to_string_pretty(&events)
            .map_err(|e| KoreosError::SerializationError { source: e.to_string() })
    }
}

/// Audit configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditConfig {
    pub min_level: AuditLevel,
    pub max_events: usize,
    pub retention_days: u32,
    pub enable_console: bool,
    pub enable_file: bool,
    pub file_path: Option<String>,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            min_level: AuditLevel::Info,
            max_events: 10000,
            retention_days: 90,
            enable_console: true,
            enable_file: false,
            file_path: None,
        }
    }
}

/// Audit event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: Uuid,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub level: AuditLevel,
    pub category: AuditCategory,
    pub action: String,
    pub actor: ActorInfo,
    pub target: Option<TargetInfo>,
    pub outcome: AuditOutcome,
    pub details: HashMap<String, serde_json::Value>,
    pub correlation_id: Option<Uuid>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Audit log levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditLevel {
    Debug = 0,
    Info = 1,
    Warning = 2,
    Error = 3,
    Critical = 4,
}

/// Audit event categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditCategory {
    Authentication,
    Authorization,
    DataAccess,
    DataModification,
    Configuration,
    Security,
    System,
    Plugin,
    Agent,
    Workflow,
}

/// Actor information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorInfo {
    pub id: String,
    pub type_: ActorType,
    pub name: Option<String>,
    pub roles: Vec<String>,
}

/// Actor types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorType {
    User,
    System,
    Agent,
    Plugin,
    Service,
    Anonymous,
}

/// Target information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetInfo {
    pub id: String,
    pub type_: String,
    pub name: Option<String>,
}

/// Audit outcome
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Success,
    Failure,
    Denied,
    Error,
}

/// Filter for querying audit events
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditFilter {
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    pub level: Option<AuditLevel>,
    pub category: Option<AuditCategory>,
    pub actor_id: Option<String>,
    pub action: Option<String>,
    pub outcome: Option<AuditOutcome>,
    pub correlation_id: Option<Uuid>,
    pub limit: Option<usize>,
}

impl AuditFilter {
    fn matches(&self, event: &AuditEvent) -> bool {
        if let Some(start) = self.start_time {
            if event.timestamp < start { return false; }
        }
        if let Some(end) = self.end_time {
            if event.timestamp > end { return false; }
        }
        if let Some(level) = self.level {
            if event.level < level { return false; }
        }
        if let Some(cat) = self.category {
            if event.category != cat { return false; }
        }
        if let Some(actor) = &self.actor_id {
            if event.actor.id != *actor { return false; }
        }
        if let Some(action) = &self.action {
            if !event.action.contains(action) { return false; }
        }
        if let Some(outcome) = self.outcome {
            if event.outcome != outcome { return false; }
        }
        if let Some(corr) = self.correlation_id {
            if event.correlation_id != Some(corr) { return false; }
        }
        true
    }
}

/// Helper functions for common audit events
pub mod events {
    use super::*;
    use std::collections::HashMap;

    pub fn login_success(user_id: &str, ip: Option<String>) -> AuditEvent {
        AuditEvent {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            level: AuditLevel::Info,
            category: AuditCategory::Authentication,
            action: "login".to_string(),
            actor: ActorInfo { id: user_id.to_string(), type_: ActorType::User, name: None, roles: vec![] },
            target: None,
            outcome: AuditOutcome::Success,
            details: HashMap::new(),
            correlation_id: None,
            ip_address: ip,
            user_agent: None,
        }
    }

    pub fn login_failure(username: &str, reason: &str, ip: Option<String>) -> AuditEvent {
        let mut details = HashMap::new();
        details.insert("reason".to_string(), serde_json::Value::String(reason.to_string()));
        
        AuditEvent {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            level: AuditLevel::Warning,
            category: AuditCategory::Authentication,
            action: "login".to_string(),
            actor: ActorInfo { id: username.to_string(), type_: ActorType::User, name: None, roles: vec![] },
            target: None,
            outcome: AuditOutcome::Failure,
            details,
            correlation_id: None,
            ip_address: ip,
            user_agent: None,
        }
    }

    pub fn permission_denied(user_id: &str, resource: &str, action: &str) -> AuditEvent {
        let mut details = HashMap::new();
        details.insert("resource".to_string(), serde_json::Value::String(resource.to_string()));
        details.insert("action".to_string(), serde_json::Value::String(action.to_string()));
        
        AuditEvent {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            level: AuditLevel::Warning,
            category: AuditCategory::Authorization,
            action: "access_denied".to_string(),
            actor: ActorInfo { id: user_id.to_string(), type_: ActorType::User, name: None, roles: vec![] },
            target: Some(TargetInfo { id: resource.to_string(), type_: "resource".to_string(), name: None }),
            outcome: AuditOutcome::Denied,
            details,
            correlation_id: None,
            ip_address: None,
            user_agent: None,
        }
    }

    pub fn data_access(user_id: &str, resource_type: &str, resource_id: &str) -> AuditEvent {
        AuditEvent {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            level: AuditLevel::Info,
            category: AuditCategory::DataAccess,
            action: "read".to_string(),
            actor: ActorInfo { id: user_id.to_string(), type_: ActorType::User, name: None, roles: vec![] },
            target: Some(TargetInfo { id: resource_id.to_string(), type_: resource_type.to_string(), name: None }),
            outcome: AuditOutcome::Success,
            details: HashMap::new(),
            correlation_id: None,
            ip_address: None,
            user_agent: None,
        }
    }

    pub fn data_modification(user_id: &str, resource_type: &str, resource_id: &str, action: &str) -> AuditEvent {
        AuditEvent {
            id: Uuid::new_v4(),
            timestamp: chrono::Utc::now(),
            level: AuditLevel::Info,
            category: AuditCategory::DataModification,
            action: action.to_string(),
            actor: ActorInfo { id: user_id.to_string(), type_: ActorType::User, name: None, roles: vec![] },
            target: Some(TargetInfo { id: resource_id.to_string(), type_: resource_type.to_string(), name: None }),
            outcome: AuditOutcome::Success,
            details: HashMap::new(),
            correlation_id: None,
            ip_address: None,
            user_agent: None,
        }
    }
}