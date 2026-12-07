//! Event Bus
//!
//! Central event bus for publishing and subscribing to events.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use koreos_common::id::EntityId;
use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent};
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info, instrument};

use crate::handler::EventHandler;
use crate::publisher::EventPublisher;
use crate::subscriber::EventSubscriber;

/// Event bus for distributing events to handlers
pub struct EventBus {
    activity_sender: broadcast::Sender<ActivityEvent>,
    audit_sender: broadcast::Sender<AuditEvent>,
    domain_sender: broadcast::Sender<DomainEvent>,
    handlers: Arc<RwLock<HashMap<String, Vec<Arc<dyn EventHandler>>>>>,
    subscriber_count: Arc<RwLock<HashMap<String, usize>>>,
}

impl EventBus {
    /// Create a new event bus
    pub fn new(buffer_size: usize) -> Self {
        let (activity_sender, _) = broadcast::channel(buffer_size);
        let (audit_sender, _) = broadcast::channel(buffer_size);
        let (domain_sender, _) = broadcast::channel(buffer_size);

        Self {
            activity_sender,
            audit_sender,
            domain_sender,
            handlers: Arc::new(RwLock::new(HashMap::new())),
            subscriber_count: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get activity event receiver
    pub fn activity_receiver(&self) -> broadcast::Receiver<ActivityEvent> {
        self.activity_sender.subscribe()
    }

    /// Get audit event receiver
    pub fn audit_receiver(&self) -> broadcast::Receiver<AuditEvent> {
        self.audit_sender.subscribe()
    }

    /// Get domain event receiver
    pub fn domain_receiver(&self) -> broadcast::Receiver<DomainEvent> {
        self.domain_sender.subscribe()
    }

    /// Register a handler for an event type
    pub async fn register_handler(&self, event_type: &str, handler: Arc<dyn EventHandler>) {
        let mut handlers = self.handlers.write().await;
        handlers.entry(event_type.to_string()).or_default().push(handler);
        info!("Registered handler for event type: {}", event_type);
    }

    /// Unregister a handler
    pub async fn unregister_handler(&self, event_type: &str, handler_id: &str) {
        let mut handlers = self.handlers.write().await;
        if let Some(handler_list) = handlers.get_mut(event_type) {
            handler_list.retain(|h| h.id() != handler_id);
            if handler_list.is_empty() {
                handlers.remove(event_type);
            }
        }
    }

    /// Get handler count for event type
    pub async fn handler_count(&self, event_type: &str) -> usize {
        let handlers = self.handlers.read().await;
        handlers.get(event_type).map(|h| h.len()).unwrap_or(0)
    }

    /// Publish an activity event
    #[instrument(skip(self, event))]
    pub async fn publish_activity(&self, event: ActivityEvent) {
        debug!("Publishing activity event: {} for entity {}", event.action, event.entity_id);
        if let Err(e) = self.activity_sender.send(event.clone()) {
            error!("Failed to publish activity event: {}", e);
        }
        await self.dispatch_to_handlers("activity", &event).await;
    }

    /// Publish an audit event
    #[instrument(skip(self, event))]
    pub async fn publish_audit(&self, event: AuditEvent) {
        debug!("Publishing audit event: {} for resource {}", event.event_type, event.resource_id.unwrap_or_default());
        if let Err(e) = self.audit_sender.send(event.clone()) {
            error!("Failed to publish audit event: {}", e);
        }
        await self.dispatch_to_handlers("audit", &event).await;
    }

    /// Publish a domain event
    #[instrument(skip(self, event))]
    pub async fn publish_domain(&self, event: DomainEvent) {
        debug!("Publishing domain event: {} for aggregate {}", event.event_type, event.aggregate_id);
        if let Err(e) = self.domain_sender.send(event.clone()) {
            error!("Failed to publish domain event: {}", e);
        }
        await self.dispatch_to_handlers("domain", &event).await;
    }

    /// Dispatch event to registered handlers
    async fn dispatch_to_handlers(&self, event_category: &str, event: &dyn std::fmt::Debug) {
        let handlers = self.handlers.read().await;
        let event_type = format!("{}:{}", event_category, std::any::type_name_of_val(event));
        
        if let Some(handler_list) = handlers.get(&event_type) {
            for handler in handler_list {
                if let Err(e) = handler.handle(event).await {
                    error!("Handler {} failed for event {}: {}", handler.id(), event_type, e);
                }
            }
        }
    }

    /// Get subscriber counts
    pub async fn subscriber_counts(&self) -> HashMap<String, usize> {
        let counts = self.subscriber_count.read().await;
        counts.clone()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(1000)
    }
}

/// Event publisher trait for publishing events
#[async_trait]
pub trait EventPublisherTrait: Send + Sync {
    async fn publish_activity(&self, event: ActivityEvent);
    async fn publish_audit(&self, event: AuditEvent);
    async fn publish_domain(&self, event: DomainEvent);
}

#[async_trait]
impl EventPublisherTrait for EventBus {
    async fn publish_activity(&self, event: ActivityEvent) {
        self.publish_activity(event).await;
    }

    async fn publish_audit(&self, event: AuditEvent) {
        self.publish_audit(event).await;
    }

    async fn publish_domain(&self, event: DomainEvent) {
        self.publish_domain(event).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koreos_common::id::EntityId;
    use koreos_domain::activity::{ActivityAction, ActivityEvent};
    use chrono::Utc;

    #[tokio::test]
    async fn test_event_bus_creation() {
        let bus = EventBus::new(100);
        assert_eq!(bus.handler_count("activity").await, 0);
    }

    #[tokio::test]
    async fn test_publish_activity() {
        let bus = EventBus::new(100);
        let mut receiver = bus.activity_receiver();

        let event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id: EntityId::new_v7(),
            project_id: None,
            entity_type: "Task".to_string(),
            entity_id: EntityId::new_v7(),
            action: ActivityAction::Created,
            actor_id: EntityId::new_v7(),
            changes: std::collections::HashMap::new(),
            metadata: std::collections::HashMap::new(),
            created_at: Utc::now(),
        };

        bus.publish_activity(event.clone()).await;

        let received = receiver.try_recv();
        assert!(received.is_ok());
        assert_eq!(received.unwrap().action, ActivityAction::Created);
    }
}