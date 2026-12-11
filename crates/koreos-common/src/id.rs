//! Entity Identification
//!
//! This module provides type-safe entity identifiers and ID generation strategies.
//! It supports both UUID (v4, v7) and ULID for different use cases.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ulid::Ulid;
use uuid::Uuid;

/// Type-safe entity identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub Uuid);

impl EntityId {
    /// Generate a new random UUID v4
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Generate a new time-ordered UUID v7
    pub fn new_v7() -> Self {
        Self(Uuid::now_v7())
    }

    /// Create from a UUID
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// Create from a ULID
    pub fn from_ulid(ulid: Ulid) -> Self {
        // Convert ULID to UUID via bytes
        let bytes = ulid.to_bytes();
        Self(Uuid::from_bytes(bytes))
    }

    /// Parse from string
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Uuid::parse_str(s).map(Self)
    }

    /// Get the inner UUID
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    /// Get the inner UUID as bytes
    pub fn as_bytes(&self) -> &[u8; 16] {
        self.0.as_bytes()
    }

    /// Convert to ULID if the UUID was generated from ULID
    pub fn to_ulid(&self) -> Option<Ulid> {
        // Try to convert UUID bytes to ULID
        Some(Ulid::from_bytes(self.0.as_bytes().clone()))
    }

    /// Check if this is a nil UUID
    pub fn is_nil(&self) -> bool {
        self.0.is_nil()
    }

    /// Get the timestamp from UUID v7 or ULID
    pub fn timestamp(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        // Try UUID v7 first
        if self.0.get_version() == Some(uuid::Version::SortRand) {
            return self.0.get_timestamp().and_then(|ts| {
                let (secs, nanos) = ts.to_unix();
                chrono::DateTime::from_timestamp(secs as i64, nanos).map(|dt| dt.with_timezone(&chrono::Utc))
            });
        }

        // Try ULID
        self.to_ulid().map(|ulid| {
            let ms = ulid.datetime().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as i64;
            chrono::DateTime::from_timestamp_millis(ms).map(|dt| dt.with_timezone(&chrono::Utc))
        }).flatten()
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new_v7()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::LowerHex for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, f)
    }
}

impl fmt::UpperHex for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}

impl Serialize for EntityId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for EntityId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        EntityId::parse(&s).map_err(serde::de::Error::custom)
    }
}

impl From<Uuid> for EntityId {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<EntityId> for Uuid {
    fn from(id: EntityId) -> Self {
        id.0
    }
}

impl From<Ulid> for EntityId {
    fn from(ulid: Ulid) -> Self {
        Self::from_ulid(ulid)
    }
}

impl FromStr for EntityId {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Trait for ID generators
pub trait IdGenerator: Send + Sync {
    fn generate(&self) -> EntityId;
}

/// UUID v4 generator (random)
#[derive(Debug, Clone, Copy, Default)]
pub struct UuidGenerator;

impl IdGenerator for UuidGenerator {
    fn generate(&self) -> EntityId {
        EntityId::new()
    }
}

/// UUID v7 generator (time-ordered)
#[derive(Debug, Clone, Copy, Default)]
pub struct UuidV7Generator;

impl IdGenerator for UuidV7Generator {
    fn generate(&self) -> EntityId {
        EntityId::new_v7()
    }
}

/// ULID generator (time-ordered, base32 encoded)
#[derive(Debug, Clone, Copy, Default)]
pub struct UlidGenerator;

impl IdGenerator for UlidGenerator {
    fn generate(&self) -> EntityId {
        EntityId::from_ulid(Ulid::new())
    }
}

/// Thread-safe ID generator using UUID v7
#[derive(Debug, Default)]
pub struct DefaultIdGenerator;

impl IdGenerator for DefaultIdGenerator {
    fn generate(&self) -> EntityId {
        EntityId::new_v7()
    }
}

/// Newtype for workspace IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkspaceId(pub EntityId);

impl WorkspaceId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for WorkspaceId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<WorkspaceId> for EntityId {
    fn from(id: WorkspaceId) -> Self {
        id.0
    }
}

impl fmt::Display for WorkspaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for project IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProjectId(pub EntityId);

impl ProjectId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for ProjectId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<ProjectId> for EntityId {
    fn from(id: ProjectId) -> Self {
        id.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for task IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskId(pub EntityId);

impl TaskId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for TaskId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<TaskId> for EntityId {
    fn from(id: TaskId) -> Self {
        id.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for user IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub EntityId);

impl UserId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for UserId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<UserId> for EntityId {
    fn from(id: UserId) -> Self {
        id.0
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for knowledge collection IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KnowledgeCollectionId(pub EntityId);

impl KnowledgeCollectionId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for KnowledgeCollectionId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<KnowledgeCollectionId> for EntityId {
    fn from(id: KnowledgeCollectionId) -> Self {
        id.0
    }
}

impl fmt::Display for KnowledgeCollectionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for knowledge item IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KnowledgeItemId(pub EntityId);

impl KnowledgeItemId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for KnowledgeItemId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<KnowledgeItemId> for EntityId {
    fn from(id: KnowledgeItemId) -> Self {
        id.0
    }
}

impl fmt::Display for KnowledgeItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for document IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocumentId(pub EntityId);

impl DocumentId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for DocumentId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<DocumentId> for EntityId {
    fn from(id: DocumentId) -> Self {
        id.0
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for agent IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AgentId(pub EntityId);

impl AgentId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for AgentId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<AgentId> for EntityId {
    fn from(id: AgentId) -> Self {
        id.0
    }
}

impl fmt::Display for AgentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for workflow IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkflowId(pub EntityId);

impl WorkflowId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for WorkflowId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<WorkflowId> for EntityId {
    fn from(id: WorkflowId) -> Self {
        id.0
    }
}

impl fmt::Display for WorkflowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for workflow execution IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkflowExecutionId(pub EntityId);

impl WorkflowExecutionId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for WorkflowExecutionId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<WorkflowExecutionId> for EntityId {
    fn from(id: WorkflowExecutionId) -> Self {
        id.0
    }
}

impl fmt::Display for WorkflowExecutionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for plugin IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PluginId(pub EntityId);

impl PluginId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for PluginId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<PluginId> for EntityId {
    fn from(id: PluginId) -> Self {
        id.0
    }
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Newtype for integration IDs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IntegrationId(pub EntityId);

impl IntegrationId {
    pub fn new() -> Self {
        Self(EntityId::new_v7())
    }
}

impl From<EntityId> for IntegrationId {
    fn from(id: EntityId) -> Self {
        Self(id)
    }
}

impl From<IntegrationId> for EntityId {
    fn from(id: IntegrationId) -> Self {
        id.0
    }
}

impl fmt::Display for IntegrationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_id_generation() {
        let id1 = EntityId::new();
        let id2 = EntityId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_entity_id_v7_ordering() {
        let id1 = EntityId::new_v7();
        std::thread::sleep(std::time::Duration::from_millis(1));
        let id2 = EntityId::new_v7();
        assert!(id1 < id2);
    }

    #[test]
    fn test_entity_id_serialization() {
        let id = EntityId::new_v7();
        let json = serde_json::to_string(&id).unwrap();
        let deserialized: EntityId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, deserialized);
    }

    #[test]
    fn test_typed_ids() {
        let workspace_id = WorkspaceId::new();
        let project_id = ProjectId::new();
        let task_id = TaskId::new();

        // They should not be equal even if same underlying UUID (which they won't be)
        assert_ne!(workspace_id, WorkspaceId::from(project_id.into()));
    }

    #[test]
    fn test_id_generators() {
        let uuid_gen = UuidGenerator;
        let v7_gen = UuidV7Generator;
        let ulid_gen = UlidGenerator;

        let id1 = uuid_gen.generate();
        let id2 = v7_gen.generate();
        let id3 = ulid_gen.generate();

        assert!(!id1.is_nil());
        assert!(!id2.is_nil());
        assert!(!id3.is_nil());
    }
}