//! Event Subscriber
//!
//! High-level event subscription utilities.

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent};
use tokio::sync::broadcast;
use tracing::{debug, error, info};
use std::sync::Arc;

use crate::bus::EventBus;
use crate::handler::EventHandler;

/// Event subscriber for consuming events
pub struct EventSubscriber {
    bus: Arc<EventBus>,
    activity_receiver: broadcast::Receiver<ActivityEvent>,
    audit_receiver: broadcast::Receiver<AuditEvent>,
    domain_receiver: broadcast::Receiver<DomainEvent>,
}

impl EventSubscriber {
    /// Create a new event subscriber
    pub fn new(bus: Arc<EventBus>) -> Self {
        Self {
            activity_receiver: bus.activity_receiver(),
            audit_receiver: bus.audit_receiver(),
            domain_receiver: bus.domain_receiver(),
            bus,
        }
    }

    /// Subscribe to activity events with a handler
    pub async fn subscribe_activity<F>(&mut self, handler: F) -> Result<()>
    where
        F: Fn(ActivityEvent) -> Result<()> + Send + Sync + 'static,
    {
        let mut receiver = self.activity_receiver.resubscribe();
        tokio::spawn(async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => {
                        if let Err(e) = handler(event) {
                            error!("Activity event handler error: {}", e);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        debug!("Activity event subscriber lagged by {} messages", n);
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        info!("Activity event channel closed");
                        break;
                    }
                }
            }
        });
        Ok(())
    }

    /// Subscribe to audit events with a handler
    pub async fn subscribe_audit<F>(&mut self, handler: F) -> Result<()>
    where
        F: Fn(AuditEvent) -> Result<()> + Send + Sync + 'static,
    {
        let mut receiver = self.audit_receiver.resubscribe();
        tokio::spawn(async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => {
                        if let Err(e) = handler(event) {
                            error!("Audit event handler error: {}", e);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        debug!("Audit event subscriber lagged by {} messages", n);
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        info!("Audit event channel closed");
                        break;
                    }
                }
            }
        });
        Ok(())
    }

    /// Subscribe to domain events with a handler
    pub async fn subscribe_domain<F>(&mut self, handler: F) -> Result<()>
    where
        F: Fn(DomainEvent) -> Result<()> + Send + Sync + 'static,
    {
        let mut receiver = self.domain_receiver.resubscribe();
        tokio::spawn(async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => {
                        if let Err(e) = handler(event) {
                            error!("Domain event handler error: {}", e);
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        debug!("Domain event subscriber lagged by {} messages", n);
                    }
                    Err(broadcast::error::RecvError::Closed) => {
                        info!("Domain event channel closed");
                        break;
                    }
                }
            }
        });
        Ok(())
    }

    /// Register a typed handler
    pub async fn register_handler(&self, handler: Arc<dyn EventHandler>) {
        for event_type in handler.event_types() {
            self.bus.register_handler(&event_type, handler.clone()).await;
        }
    }
}

/// Filter for event subscription
#[derive(Debug, Clone, Default)]
pub struct EventFilter {
    pub workspace_ids: Vec<koreos_common::id::EntityId>,
    pub entity_types: Vec<String>,
    pub actions: Vec<koreos_domain::activity::ActivityAction>,
    pub actor_ids: Vec<koreos_common::id::EntityId>,
    pub event_types: Vec<String>,
}

impl EventFilter {
    pub fn matches_activity(&self, event: &ActivityEvent) -> bool {
        if !self.workspace_ids.is_empty() && !self.workspace_ids.contains(&event.workspace_id) {
            return false;
        }
        if !self.entity_types.is_empty() && !self.entity_types.contains(&event.entity_type) {
            return false;
        }
        if !self.actions.is_empty() && !self.actions.contains(&event.action) {
            return false;
        }
        if !self.actor_ids.is_empty() && !self.actor_ids.contains(&event.actor_id) {
            return false;
        }
        true
    }

    pub fn matches_audit(&self, event: &AuditEvent) -> bool {
        if !self.workspace_ids.is_empty() && !self.workspace_ids.contains(&event.workspace_id) {
            return false;
        }
        if !self.event_types.is_empty() && !self.event_types.contains(&format!("{:?}", event.event_type)) {
            return false;
        }
        if !self.actor_ids.is_empty() && !self.actor_ids.contains(&event.actor_id) {
            return false;
        }
        true
    }
}

/// Filtered event subscriber
pub struct FilteredEventSubscriber {
    subscriber: EventSubscriber,
    filter: EventFilter,
}

impl FilteredEventSubscriber {
    pub fn new(subscriber: EventSubscriber, filter: EventFilter) -> Self {
        Self { subscriber, filter }
    }

    pub async fn subscribe_activity<F>(&mut self, handler: F) -> Result<()>
    where
        F: Fn(ActivityEvent) -> Result<()> + Send + Sync + 'static,
    {
        let filter = self.filter.clone();
        self.subscriber.subscribe_activity(move |event| {
            if filter.matches_activity(&event) {
                handler(event)
            } else {
                Ok(())
            }
        }).await
    }

    pub async fn subscribe_audit<F>(&mut self, handler: F) -> Result<()>
    where
        F: Fn(AuditEvent) -> Result<()> + Send + Sync + 'static,
    {
        let filter = self.filter.clone();
        self.subscriber.subscribe_audit(move |event| {
            if filter.matches_audit(&event) {
                handler(event)
            } else {
                Ok(())
            }
        }).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::EventBus;
    use koreos_common::id::EntityId;
    use koreos_domain::activity::{ActivityAction, ActivityEvent};
    use std::sync::Arc;
    use tokio::sync::Mutex;

    #[tokio::test]
    async fn test_subscriber() {
        let bus = Arc::new(EventBus::new(100));
        let mut subscriber = EventSubscriber::new(bus.clone());
        let received = Arc::new(Mutex::new(Vec::new()));
        let received_clone = received.clone();

        subscriber.subscribe_activity(move |event| {
            received_clone.lock().await.push(event);
            Ok(())
        }).await.unwrap();

        // Publish an event
        let event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id: EntityId::new_v7(),
            project_id: None,
            entity_type: "Task".to_string(),
            entity_id: EntityId::new_v7(),
            action: ActivityAction::Created,
            actor_id: EntityId::new_v7(),
            changes: Default::default(),
            metadata: Default::default(),
            created_at: Default::default(),
        };
        bus.publish_activity(event.clone()).await;

        // Give time for processing
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        let events = received.lock().await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].action, ActivityAction::Created);
    }

    #[test]
    fn test_event_filter() {
        let workspace_id = EntityId::new_v7();
        let filter = EventFilter {
            workspace_ids: vec![workspace_id],
            entity_types: vec!["Task".to_string()],
            actions: vec![ActivityAction::Created],
            ..Default::default()
        };

        let matching_event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id,
            project_id: None,
            entity_type: "Task".to_string(),
            entity_id: EntityId::new_v7(),
            action: ActivityAction::Created,
            actor_id: EntityId::new_v7(),
            changes: Default::default(),
            metadata: Default::default(),
            created_at: Default::default(),
        };
        assert!(filter.matches_activity(&matching_event));

        let non_matching_event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id: EntityId::new_v7(),
            project_id: None,
            entity_type: "Project".to_string(),
            entity_id: EntityId::new_v7(),
            action: ActivityAction::Created,
            actor_id: EntityId::new_v7(),
            changes: Default::default(),
            metadata: Default::default(),
            created_at: Default::default(),
        };
        assert!(!filter.matches_activity(&non_matching_event));
    }
}