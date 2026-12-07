//! KoreOS Storage Layer
//!
//! This crate provides repository implementations for data access
//! using SQLx and SQLite.

pub mod migrations;
pub mod repositories;
pub mod sqlite;

pub use migrations::get_migrations;
pub use repositories::*;
pub use sqlite::SqliteRepository;

/// Prelude for storage
pub mod prelude {
    pub use crate::migrations::get_migrations;
    pub use crate::repositories::*;
    pub use crate::sqlite::SqliteRepository;
    pub use koreos_common::prelude::*;
    pub use koreos_domain::prelude::*;
}