//! KoreOS Events
//!
//! This crate provides the event system for KoreOS, including
//! event publishing, subscription, and handling.

pub mod bus;
pub mod handler;
pub mod publisher;
pub mod subscriber;

pub use bus::{EventBus, EventPublisherTrait};
pub use handler::EventHandler;
pub use publisher::EventPublisher;
pub use subscriber::EventSubscriber;

/// Prelude for events
pub mod prelude {
    pub use crate::bus::EventBus;
    pub use crate::handler::EventHandler;
    pub use crate::publisher::EventPublisher;
    pub use crate::subscriber::EventSubscriber;
    pub use koreos_common::prelude::*;
    pub use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent};
}