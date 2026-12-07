//! KoreOS Application Layer
//!
//! This crate contains the application services, use cases, DTOs,
//! and service traits that define the application's business logic.

pub mod dto;
pub mod services;
pub mod state;

pub use dto::*;
pub use services::*;
pub use state::ApplicationState;

/// Prelude for application layer
pub mod prelude {
    pub use crate::dto::*;
    pub use crate::services::*;
    pub use crate::state::ApplicationState;
    pub use koreos_common::prelude::*;
    pub use koreos_domain::prelude::*;
}