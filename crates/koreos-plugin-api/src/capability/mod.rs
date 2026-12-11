//! Capability-based permission system for plugins

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::HashSet;

/// A specific capability/permission
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Capability {
    pub domain: String,
    pub action: String,
    pub resource: Option<String>,
}

impl Capability {
    pub fn new(domain: impl Into<String>, action: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            action: action.into(),
            resource: None,
        }
    }

    pub fn with_resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    pub fn matches(&self, other: &Capability) -> bool {
        self.domain == other.domain 
            && self.action == other.action
            && (self.resource.is_none() || self.resource == other.resource)
    }
}

impl std::fmt::Display for Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(resource) = &self.resource {
            write!(f, "{}:{}:{}", self.domain, self.action, resource)
        } else {
            write!(f, "{}:{}", self.domain, self.action)
        }
    }
}

/// Set of capabilities
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CapabilitySet {
    capabilities: HashSet<Capability>,
}

impl CapabilitySet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, capability: Capability) {
        self.capabilities.insert(capability);
    }

    pub fn remove(&mut self, capability: &Capability) {
        self.capabilities.remove(capability);
    }

    pub fn has(&self, capability: &Capability) -> bool {
        self.capabilities.iter().any(|c| c.matches(capability))
    }

    pub fn union(&self, other: &CapabilitySet) -> CapabilitySet {
        let mut result = self.clone();
        result.capabilities.extend(other.capabilities.clone());
        result
    }

    pub fn intersection(&self, other: &CapabilitySet) -> CapabilitySet {
        let mut result = CapabilitySet::new();
        for cap in &self.capabilities {
            if other.has(cap) {
                result.add(cap.clone());
            }
        }
        result
    }

    pub fn difference(&self, other: &CapabilitySet) -> CapabilitySet {
        let mut result = CapabilitySet::new();
        for cap in &self.capabilities {
            if !other.has(cap) {
                result.add(cap.clone());
            }
        }
        result
    }

    pub fn is_subset_of(&self, other: &CapabilitySet) -> bool {
        self.capabilities.iter().all(|c| other.has(c))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Capability> {
        self.capabilities.iter()
    }

    pub fn len(&self) -> usize {
        self.capabilities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.capabilities.is_empty()
    }
}

/// Permission request from a plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub plugin_id: String,
    pub capabilities: Vec<Capability>,
    pub justification: HashMap<String, String>, // capability -> justification
}

/// Permission grant/denial
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub plugin_id: String,
    pub capability: Capability,
    pub granted: bool,
    pub granted_by: String,
    pub granted_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub conditions: Vec<PermissionCondition>,
}

/// Condition on a permission grant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionCondition {
    pub field: String,
    pub operator: ConditionOperator,
    pub value: serde_json::Value,
}

/// Condition operators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    Equals,
    NotEquals,
    Contains,
    Matches,
    GreaterThan,
    LessThan,
}

/// Standard capability domains
pub mod domains {
    pub const FILE_SYSTEM: &str = "filesystem";
    pub const NETWORK: &str = "network";
    pub const DATABASE: &str = "database";
    pub const PROCESS: &str = "process";
    pub const UI: &str = "ui";
    pub const CONFIG: &str = "config";
    pub const EVENTS: &str = "events";
    pub const AGENTS: &str = "agents";
    pub const WORKFLOWS: &str = "workflows";
    pub const PLUGINS: &str = "plugins";
    pub const SYSTEM: &str = "system";
}

/// Standard capability actions
pub mod actions {
    pub const READ: &str = "read";
    pub const WRITE: &str = "write";
    pub const EXECUTE: &str = "execute";
    pub const LIST: &str = "list";
    pub const CREATE: &str = "create";
    pub const DELETE: &str = "delete";
    pub const ADMIN: &str = "admin";
}

/// Predefined common capabilities
pub mod common {
    use super::*;

    pub fn filesystem_read(path: &str) -> Capability {
        Capability::new(domains::FILE_SYSTEM, actions::READ).with_resource(path)
    }

    pub fn filesystem_write(path: &str) -> Capability {
        Capability::new(domains::FILE_SYSTEM, actions::WRITE).with_resource(path)
    }

    pub fn network_request(host: &str) -> Capability {
        Capability::new(domains::NETWORK, actions::EXECUTE).with_resource(host)
    }

    pub fn database_query(db: &str) -> Capability {
        Capability::new(domains::DATABASE, actions::READ).with_resource(db)
    }

    pub fn database_write(db: &str) -> Capability {
        Capability::new(domains::DATABASE, actions::WRITE).with_resource(db)
    }

    pub fn process_spawn(cmd: &str) -> Capability {
        Capability::new(domains::PROCESS, actions::EXECUTE).with_resource(cmd)
    }

    pub fn ui_notify() -> Capability {
        Capability::new(domains::UI, actions::EXECUTE)
    }

    pub fn config_read(key: &str) -> Capability {
        Capability::new(domains::CONFIG, actions::READ).with_resource(key)
    }

    pub fn config_write(key: &str) -> Capability {
        Capability::new(domains::CONFIG, actions::WRITE).with_resource(key)
    }

    pub fn events_publish(event_type: &str) -> Capability {
        Capability::new(domains::EVENTS, actions::CREATE).with_resource(event_type)
    }

    pub fn events_subscribe(event_type: &str) -> Capability {
        Capability::new(domains::EVENTS, actions::READ).with_resource(event_type)
    }
}