//! KoreOS Common Utilities
//!
//! This crate provides shared utilities, error types, configuration,
//! and common traits used across all KoreOS crates.

pub mod config;
pub mod error;
pub mod id;
pub mod pagination;
pub mod validation;
pub mod utils;

pub use error::{Error, Result};
pub use id::{EntityId, IdGenerator, UlidGenerator, UuidGenerator};
pub use pagination::{PageRequest, PageResponse, Pagination};
pub use validation::{Validatable, ValidationError, ValidationErrors};

/// Prelude for common imports
pub mod prelude {
    pub use crate::config::AppConfig;
    pub use crate::error::{Error, Result};
    pub use crate::id::{EntityId, IdGenerator, UlidGenerator, UuidGenerator};
    pub use crate::pagination::{PageRequest, PageResponse, Pagination};
    pub use crate::validation::{Validatable, ValidationError, ValidationErrors};
    pub use crate::utils::*;
    pub use chrono::{DateTime, Utc};
    pub use serde::{Deserialize, Serialize};
    pub use std::sync::Arc;
    pub use tracing::{debug, error, info, warn};
    pub use validator::Validate;
}