//! KoreOS Infrastructure Layer
//!
//! This crate provides infrastructure implementations including
//! database connections, caching, and messaging.

pub mod database;
// pub mod cache;
// pub mod messaging;

pub use database::{DatabasePool, DatabaseConfig, MigrationRunner};
// pub use cache::{RedisCache, MemoryCache};
// pub use messaging::{MessageBroker, RedisMessageBroker, InMemoryMessageBroker};

/// Prelude for infrastructure
pub mod prelude {
    pub use crate::database::{DatabasePool, DatabaseConfig, MigrationRunner};
    // pub use crate::cache::{RedisCache, MemoryCache};
    // pub use crate::messaging::{MessageBroker, RedisMessageBroker, InMemoryMessageBroker};
    pub use koreos_common::prelude::*;
}