//! KoreOS Sync - Offline-first synchronization engine
//!
//! This crate provides the synchronization infrastructure for KoreOS,
//! including outbox/inbox patterns, conflict resolution, and
//! multi-device sync coordination.

pub mod conflict;
pub mod engine;
pub mod outbox;
pub mod replication;
pub mod vector_clock;

pub use conflict::{ConflictResolver, ConflictStrategy};
pub use engine::SyncEngine;
pub use outbox::{Outbox, OutboxEntry};
pub use replication::ReplicationManager;
pub use vector_clock::VectorClock;

/// Re-export common types
pub use koreos_common::{KoreosError, KoreosResult};
pub use koreos_domain::*;