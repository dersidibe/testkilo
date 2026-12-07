//! Conflict resolution strategies for synchronization

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Strategy for resolving conflicts during sync
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictStrategy {
    /// Last write wins based on timestamp
    LastWriteWins,
    /// First write wins (preserve existing)
    FirstWriteWins,
    /// Merge changes when possible
    Merge,
    /// Manual resolution required
    Manual,
}

/// Conflict resolver trait
pub trait ConflictResolver: Send + Sync {
    fn resolve(&self, local: &[u8], remote: &[u8], strategy: ConflictStrategy) -> KoreosResult<Vec<u8>>;
    fn strategy(&self) -> ConflictStrategy;
}

/// Default conflict resolver implementation
#[derive(Debug, Default)]
pub struct DefaultConflictResolver;

impl ConflictResolver for DefaultConflictResolver {
    fn resolve(&self, local: &[u8], remote: &[u8], strategy: ConflictStrategy) -> KoreosResult<Vec<u8>> {
        match strategy {
            ConflictStrategy::LastWriteWins => Ok(remote.to_vec()),
            ConflictStrategy::FirstWriteWins => Ok(local.to_vec()),
            ConflictStrategy::Merge => {
                // Simple concatenation merge - real implementation would be smarter
                let mut merged = local.to_vec();
                merged.extend_from_slice(b"\n---MERGE---\n");
                merged.extend_from_slice(remote);
                Ok(merged)
            }
            ConflictStrategy::Manual => Err(KoreosError::ConflictResolutionRequired {
                local: local.to_vec(),
                remote: remote.to_vec(),
            }),
        }
    }

    fn strategy(&self) -> ConflictStrategy {
        ConflictStrategy::LastWriteWins
    }
}

/// Conflict metadata for tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictMetadata {
    pub entity_id: String,
    pub entity_type: String,
    pub local_version: u64,
    pub remote_version: u64,
    pub local_hash: String,
    pub remote_hash: String,
    pub strategy: ConflictStrategy,
    pub resolved: bool,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub resolved_by: Option<String>,
}