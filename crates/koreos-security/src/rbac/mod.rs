//! Role-Based Access Control (RBAC)

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// RBAC service for authorization
#[derive(Debug)]
pub struct RbacService {
    roles: Arc<RwLock<HashMap<String, Role>>>,
    policies: Arc<RwLock<HashMap<String, Policy>>>,
    user_roles: Arc<RwLock<HashMap<String, HashSet<String>>>>, // user_id -> role_ids
}

impl RbacService {
    pub fn new() -> Self {
        Self {
            roles: Arc::new(RwLock::new(HashMap::new())),
            policies: Arc::new(RwLock::new(HashMap::new())),
            user_roles: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize with default roles
    pub async fn initialize_defaults(&self) -> KoreosResult<()> {
        // Create default roles
        let admin_role = Role::new("admin", "Administrator", "Full system access")
            .with_permissions(vec![
                Permission::new("*", "*", "*"), // All permissions
            ]);

        let user_role = Role::new("user", "User", "Standard user access")
            .with_permissions(vec![
                Permission::new("workspace", "read", "*"),
                Permission::new("workspace", "write", "own"),
                Permission::new("project", "read", "*"),
                Permission::new("project", "write", "own"),
                Permission::new("task", "read", "*"),
                Permission::new("task", "write", "own"),
                Permission::new("knowledge", "read", "*"),
                Permission::new("knowledge", "write", "own"),
                Permission::new("document", "read", "*"),
                Permission::new("document", "write", "own"),
            ]);

        let viewer_role = Role::new("viewer", "Viewer", "Read-only access")
            .with_permissions(vec![
                Permission::new("workspace", "read", "*"),
                Permission::new("project", "read", "*"),
                Permission::new("task", "read", "*"),
                Permission::new("knowledge", "read", "*"),
                Permission::new("document", "read", "*"),
            ]);

        let agent_role = Role::new("agent", "AI Agent", "Agent execution permissions")
            .with_permissions(vec![
                Permission::new("workspace", "read", "*"),
                Permission::new("project", "read", "*"),
                Permission::new("task", "read", "*"),
                Permission::new("task", "write", "assigned"),
                Permission::new("knowledge", "read", "*"),
                Permission::new("knowledge", "write", "own"),
                Permission::new("tool", "execute", "safe"),
            ]);

        self.create_role(admin_role).await?;
        self.create_role(user_role).await?;
        self.create_role(viewer_role).await?;
        self.create_role(agent_role).await?;

        Ok(())
    }

    /// Create a new role
    pub async fn create_role(&self, role: Role) -> KoreosResult<()> {
        let mut roles = self.roles.write().await;
        if roles.contains_key(&role.id) {
            return Err(KoreosError::RoleAlreadyExists { id: role.id.clone() });
        }
        roles.insert(role.id.clone(), role);
        Ok(())
    }

    /// Get a role by ID
    pub async fn get_role(&self, role_id: &str) -> Option<Role> {
        self.roles.read().await.get(role_id).cloned()
    }

    /// List all roles
    pub async fn list_roles(&self) -> Vec<Role> {
        self.roles.read().await.values().cloned().collect()
    }

    /// Update a role
    pub async fn update_role(&self, role: Role) -> KoreosResult<()> {
        let mut roles = self.roles.write().await;
        if !roles.contains_key(&role.id) {
            return Err(KoreosError::RoleNotFound { id: role.id.clone() });
        }
        roles.insert(role.id.clone(), role);
        Ok(())
    }

    /// Delete a role
    pub async fn delete_role(&self, role_id: &str) -> KoreosResult<()> {
        let mut roles = self.roles.write().await;
        if roles.remove(role_id).is_none() {
            return Err(KoreosError::RoleNotFound { id: role_id.to_string() });
        }
        // Remove from user assignments
        let mut user_roles = self.user_roles.write().await;
        for roles_set in user_roles.values_mut() {
            roles_set.remove(role_id);
        }
        Ok(())
    }

    /// Assign role to user
    pub async fn assign_role(&self, user_id: &str, role_id: &str) -> KoreosResult<()> {
        if !self.roles.read().await.contains_key(role_id) {
            return Err(KoreosError::RoleNotFound { id: role_id.to_string() });
        }
        self.user_roles.write().await
            .entry(user_id.to_string())
            .or_default()
            .insert(role_id.to_string());
        Ok(())
    }

    /// Remove role from user
    pub async fn remove_role(&self, user_id: &str, role_id: &str) -> KoreosResult<()> {
        let mut user_roles = self.user_roles.write().await;
        if let Some(roles) = user_roles.get_mut(user_id) {
            roles.remove(role_id);
        }
        Ok(())
    }

    /// Get user's roles
    pub async fn get_user_roles(&self, user_id: &str) -> Vec<Role> {
        let user_roles = self.user_roles.read().await;
        let roles = self.roles.read().await;
        user_roles.get(user_id)
            .map(|role_ids| {
                role_ids.iter()
                    .filter_map(|id| roles.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Check if user has permission
    pub async fn check_permission(&self, user_id: &str, permission: &Permission) -> bool {
        let user_roles = self.get_user_roles(user_id).await;
        user_roles.iter().any(|role| role.has_permission(permission))
    }

    /// Check if user has any of the permissions
    pub async fn check_any_permission(&self, user_id: &str, permissions: &[Permission]) -> bool {
        permissions.iter().any(|p| self.check_permission(user_id, p).await)
    }

    /// Check if user has all permissions
    pub async fn check_all_permissions(&self, user_id: &str, permissions: &[Permission]) -> bool {
        permissions.iter().all(|p| self.check_permission(user_id, p).await)
    }

    /// Create a policy
    pub async fn create_policy(&self, policy: Policy) -> KoreosResult<()> {
        let mut policies = self.policies.write().await;
        if policies.contains_key(&policy.id) {
            return Err(KoreosError::PolicyAlreadyExists { id: policy.id.clone() });
        }
        policies.insert(policy.id.clone(), policy);
        Ok(())
    }

    /// Evaluate policy
    pub async fn evaluate_policy(&self, policy_id: &str, context: &PolicyContext) -> KoreosResult<PolicyDecision> {
        let policies = self.policies.read().await;
        let policy = policies.get(policy_id)
            .ok_or(KoreosError::PolicyNotFound { id: policy_id.to_string() })?;

        policy.evaluate(context)
    }
}

impl Default for RbacService {
    fn default() -> Self {
        Self::new()
    }
}

/// Role definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub id: String,
    pub name: String,
    pub description: String,
    pub permissions: Vec<Permission>,
    pub inherits: Vec<String>, // Role IDs this role inherits from
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Role {
    pub fn new(id: &str, name: &str, description: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            permissions: Vec::new(),
            inherits: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    pub fn with_permissions(mut self, permissions: Vec<Permission>) -> Self {
        self.permissions = permissions;
        self
    }

    pub fn with_inherits(mut self, inherits: Vec<String>) -> Self {
        self.inherits = inherits;
        self
    }

    pub fn has_permission(&self, permission: &Permission) -> bool {
        self.permissions.iter().any(|p| p.matches(permission))
    }

    pub fn add_permission(&mut self, permission: Permission) {
        if !self.permissions.iter().any(|p| p.matches(&permission)) {
            self.permissions.push(permission);
            self.updated_at = chrono::Utc::now();
        }
    }

    pub fn remove_permission(&mut self, permission: &Permission) {
        self.permissions.retain(|p| !p.matches(permission));
        self.updated_at = chrono::Utc::now();
    }
}

/// Permission definition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Permission {
    pub resource: String,
    pub action: String,
    pub scope: String, // *, own, assigned, team, etc.
}

impl Permission {
    pub fn new(resource: &str, action: &str, scope: &str) -> Self {
        Self {
            resource: resource.to_string(),
            action: action.to_string(),
            scope: scope.to_string(),
        }
    }

    /// Check if this permission matches another (for authorization)
    pub fn matches(&self, other: &Permission) -> bool {
        // Resource match
        if self.resource != "*" && self.resource != other.resource {
            return false;
        }
        // Action match
        if self.action != "*" && self.action != other.action {
            return false;
        }
        // Scope match (simplified - in practice would check ownership)
        if self.scope != "*" && self.scope != other.scope {
            return false;
        }
        true
    }
}

/// Policy for fine-grained access control
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: String,
    pub name: String,
    pub description: String,
    pub effect: PolicyEffect,
    pub rules: Vec<PolicyRule>,
    pub priority: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// Policy effect
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyEffect {
    Allow,
    Deny,
}

/// Policy rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub condition: PolicyCondition,
    pub permissions: Vec<Permission>,
}

/// Policy condition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyCondition {
    pub field: String,
    pub operator: PolicyOperator,
    pub value: serde_json::Value,
}

/// Policy operators
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyOperator {
    Equals,
    NotEquals,
    Contains,
    StartsWith,
    EndsWith,
    In,
    NotIn,
    GreaterThan,
    LessThan,
    Matches, // Regex
}

/// Policy evaluation context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyContext {
    pub user_id: String,
    pub roles: Vec<String>,
    pub resource: String,
    pub action: String,
    pub resource_owner: Option<String>,
    pub resource_team: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Policy decision
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub matched_rules: Vec<String>,
    pub reason: String,
}

impl Policy {
    pub fn evaluate(&self, context: &PolicyContext) -> KoreosResult<PolicyDecision> {
        let mut matched_rules = Vec::new();
        let mut allowed = self.effect == PolicyEffect::Allow; // Default based on effect

        for rule in &self.rules {
            if self.evaluate_condition(&rule.condition, context) {
                matched_rules.push(rule.condition.field.clone());
                
                // Check if rule permissions match context
                let permission = Permission::new(&context.resource, &context.action, "*");
                if rule.permissions.iter().any(|p| p.matches(&permission)) {
                    allowed = self.effect == PolicyEffect::Allow;
                    break; // First matching rule wins
                }
            }
        }

        Ok(PolicyDecision {
            allowed,
            matched_rules,
            reason: if allowed { "Policy allows access".to_string() } else { "Policy denies access".to_string() },
        })
    }

    fn evaluate_condition(&self, condition: &PolicyCondition, context: &PolicyContext) -> bool {
        let field_value = self.get_field_value(condition.field, context);
        
        match condition.operator {
            PolicyOperator::Equals => field_value == condition.value,
            PolicyOperator::NotEquals => field_value != condition.value,
            PolicyOperator::Contains => {
                if let (serde_json::Value::String(haystack), serde_json::Value::String(needle)) = (&field_value, &condition.value) {
                    haystack.contains(needle)
                } else { false }
            }
            PolicyOperator::StartsWith => {
                if let (serde_json::Value::String(haystack), serde_json::Value::String(needle)) = (&field_value, &condition.value) {
                    haystack.starts_with(needle)
                } else { false }
            }
            PolicyOperator::EndsWith => {
                if let (serde_json::Value::String(haystack), serde_json::Value::String(needle)) = (&field_value, &condition.value) {
                    haystack.ends_with(needle)
                } else { false }
            }
            PolicyOperator::In => {
                if let serde_json::Value::Array(arr) = &condition.value {
                    arr.contains(&field_value)
                } else { false }
            }
            PolicyOperator::NotIn => {
                if let serde_json::Value::Array(arr) = &condition.value {
                    !arr.contains(&field_value)
                } else { true }
            }
            PolicyOperator::GreaterThan => {
                if let (serde_json::Value::Number(a), serde_json::Value::Number(b)) = (&field_value, &condition.value) {
                    a.as_f64().unwrap_or(0.0) > b.as_f64().unwrap_or(0.0)
                } else { false }
            }
            PolicyOperator::LessThan => {
                if let (serde_json::Value::Number(a), serde_json::Value::Number(b)) = (&field_value, &condition.value) {
                    a.as_f64().unwrap_or(0.0) < b.as_f64().unwrap_or(0.0)
                } else { false }
            }
            PolicyOperator::Matches => {
                if let (serde_json::Value::String(text), serde_json::Value::String(pattern)) = (&field_value, &condition.value) {
                    regex::Regex::new(pattern).map(|re| re.is_match(text)).unwrap_or(false)
                } else { false }
            }
        }
    }

    fn get_field_value(&self, field: &str, context: &PolicyContext) -> serde_json::Value {
        match field {
            "user_id" => serde_json::Value::String(context.user_id.clone()),
            "resource" => serde_json::Value::String(context.resource.clone()),
            "action" => serde_json::Value::String(context.action.clone()),
            "resource_owner" => context.resource_owner.clone().map(serde_json::Value::String).unwrap_or(serde_json::Value::Null),
            "resource_team" => context.resource_team.clone().map(serde_json::Value::String).unwrap_or(serde_json::Value::Null),
            _ => context.metadata.get(field).cloned().unwrap_or(serde_json::Value::Null),
        }
    }
}