//! Outbox pattern implementation for reliable event publishing

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Outbox entry representing a pending operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxEntry {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: String,
    pub operation: OutboxOperation,
    pub payload: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub retry_count: u32,
    pub last_attempt: Option<chrono::DateTime<chrono::Utc>>,
    pub status: OutboxStatus,
}

/// Type of operation in the outbox
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutboxOperation {
    Create,
    Update,
    Delete,
    Custom,
}

/// Status of an outbox entry
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutboxStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    DeadLetter,
}

/// Outbox trait for persistence
pub trait Outbox: Send + Sync {
    fn append(&self, entry: OutboxEntry) -> KoreosResult<()>;
    fn get_pending(&self, limit: usize) -> KoreosResult<Vec<OutboxEntry>>;
    fn mark_completed(&self, id: Uuid) -> KoreosResult<()>;
    fn mark_failed(&self, id: Uuid, error: String) -> KoreosResult<()>;
    fn retry_failed(&self, max_retries: u32) -> KoreosResult<()>;
}

/// In-memory outbox implementation for testing
#[derive(Debug, Default)]
pub struct InMemoryOutbox {
    entries: std::sync::Arc<std::sync::Mutex<Vec<OutboxEntry>>>,
}

impl InMemoryOutbox {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Outbox for InMemoryOutbox {
    fn append(&self, entry: OutboxEntry) -> KoreosResult<()> {
        self.entries.lock().unwrap().push(entry);
        Ok(())
    }

    fn get_pending(&self, limit: usize) -> KoreosResult<Vec<OutboxEntry>> {
        let entries = self.entries.lock().unwrap();
        Ok(entries
            .iter()
            .filter(|e| matches!(e.status, OutboxStatus::Pending))
            .take(limit)
            .cloned()
            .collect())
    }

    fn mark_completed(&self, id: Uuid) -> KoreosResult<()> {
        let mut entries = self.entries.lock().unwrap();
        if let Some(entry) = entries.iter_mut().find(|e| e.id == id) {
            entry.status = OutboxStatus::Completed;
        }
        Ok(())
    }

    fn mark_failed(&self, id: Uuid, error: String) -> KoreosResult<()> {
        let mut entries = self.entries.lock().unwrap();
        if let Some(entry) = entries.iter_mut().find(|e| e.id == id) {
            entry.status = OutboxStatus::Failed;
            entry.retry_count += 1;
            entry.last_attempt = Some(chrono::Utc::now());
        }
        Ok(())
    }

    fn retry_failed(&self, max_retries: u32) -> KoreosResult<()> {
        let mut entries = self.entries.lock().unwrap();
        for entry in entries.iter_mut() {
            if matches!(entry.status, OutboxStatus::Failed) && entry.retry_count < max_retries {
                entry.status = OutboxStatus::Pending;
            } else if matches!(entry.status, OutboxStatus::Failed) {
                entry.status = OutboxStatus::DeadLetter;
            }
        }
        Ok(())
    }
}