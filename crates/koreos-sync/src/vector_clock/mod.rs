//! Vector clock implementation for causal ordering

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Vector clock for tracking causal relationships
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct VectorClock {
    clocks: HashMap<Uuid, u64>,
}

impl VectorClock {
    /// Create a new empty vector clock
    pub fn new() -> Self {
        Self::default()
    }

    /// Increment the clock for a given node
    pub fn increment(&mut self, node_id: Uuid) {
        *self.clocks.entry(node_id).or_insert(0) += 1;
    }

    /// Get the clock value for a node
    pub fn get(&self, node_id: Uuid) -> u64 {
        self.clocks.get(&node_id).copied().unwrap_or(0)
    }

    /// Merge with another vector clock (take max of each)
    pub fn merge(&mut self, other: &VectorClock) {
        for (node, time) in &other.clocks {
            let entry = self.clocks.entry(*node).or_insert(0);
            *entry = (*entry).max(*time);
        }
    }

    /// Check if this clock happens before another
    pub fn happens_before(&self, other: &VectorClock) -> bool {
        let mut at_least_one_less = false;
        for (node, time) in &self.clocks {
            let other_time = other.clocks.get(node).copied().unwrap_or(0);
            if time > &other_time {
                return false;
            }
            if time < &other_time {
                at_least_one_less = true;
            }
        }
        // Check for nodes in other but not in self
        for (node, time) in &other.clocks {
            if !self.clocks.contains_key(node) && *time > 0 {
                at_least_one_less = true;
            }
        }
        at_least_one_less
    }

    /// Check if this clock is concurrent with another
    pub fn concurrent_with(&self, other: &VectorClock) -> bool {
        !self.happens_before(other) && !other.happens_before(self)
    }

    /// Get all nodes in the clock
    pub fn nodes(&self) -> Vec<Uuid> {
        self.clocks.keys().copied().collect()
    }

    /// Get the total tick count
    pub fn total_ticks(&self) -> u64 {
        self.clocks.values().sum()
    }
}

/// Vector clock with associated node ID
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StampedVectorClock {
    pub node_id: Uuid,
    pub clock: VectorClock,
}

impl StampedVectorClock {
    pub fn new(node_id: Uuid) -> Self {
        let mut clock = VectorClock::new();
        clock.increment(node_id);
        Self { node_id, clock }
    }

    pub fn increment(&mut self) {
        self.clock.increment(self.node_id);
    }

    pub fn merge(&mut self, other: &StampedVectorClock) {
        self.clock.merge(&other.clock);
    }
}