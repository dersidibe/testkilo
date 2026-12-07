//! Event Publisher
//!
//! High-level event publishing utilities.

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::EntityId;
use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent, ActivityAction, ActivityChange, EventSeverity};
use std::collections::HashMap;
use chrono::Utc;

use crate::EventPublisherTrait;

/// Event publisher for creating and publishing events
pub struct EventPublisher {
    bus: Arc<dyn EventPublisherTrait>,
}

impl EventPublisher {
    pub fn new(bus: Arc<dyn EventPublisherTrait>) -> Self {
        Self { bus }
    }

    /// Publish an activity event
    pub async fn publish_activity(&self, event: ActivityEvent) -> Result<()> {
        self.bus.publish_activity(event).await;
        Ok(())
    }

    /// Publish an audit event
    pub async fn publish_audit(&self, event: AuditEvent) -> Result<()> {
        self.bus.publish_audit(event).await;
        Ok(())
    }

    /// Publish a domain event
    pub async fn publish_domain(&self, event: DomainEvent) -> Result<()> {
        self.bus.publish_domain(event).await;
        Ok(())
    }

    /// Create and publish an activity event
    pub async fn activity(
        &self,
        workspace_id: EntityId,
        entity_type: &str,
        entity_id: EntityId,
        action: ActivityAction,
        actor_id: EntityId,
    ) -> Result<()> {
        let event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id,
            project_id: None,
            entity_type: entity_type.to_string(),
            entity_id,
            action,
            actor_id,
            changes: HashMap::new(),
            metadata: HashMap::new(),
            created_at: Utc::now(),
        };
        self.publish_activity(event).await
    }

    /// Create and publish an activity event with changes
    pub async fn activity_with_changes(
        &self,
        workspace_id: EntityId,
        entity_type: &str,
        entity_id: EntityId,
        action: ActivityAction,
        actor_id: EntityId,
        changes: HashMap<String, ActivityChange>,
    ) -> Result<()> {
        let event = ActivityEvent {
            id: EntityId::new_v7(),
            workspace_id,
            project_id: None,
            entity_type: entity_type.to_string(),
            entity_id,
            action,
            actor_id,
            changes,
            metadata: HashMap::new(),
            created_at: Utc::now(),
        };
        self.publish_activity(event).await
    }

    /// Create and publish an audit event
    pub async fn audit(
        &self,
        workspace_id: EntityId,
        event_type: koreos_domain::activity::AuditEventType,
        actor_id: EntityId,
        resource_type: &str,
        action: &str,
        outcome: koreos_domain::activity::AuditOutcome,
    ) -> Result<()> {
        let event = AuditEvent {
            id: EntityId::new_v7(),
            workspace_id,
            event_type,
            actor_id,
            actor_ip: None,
            actor_user_agent: None,
            resource_type: resource_type.to_string(),
            resource_id: None,
            action: action.to_string(),
            outcome,
            reason: None,
            metadata: HashMap::new(),
            created_at: Utc::now(),
        };
        self.publish_audit(event).await
    }

    /// Create and publish a domain event
    pub async fn domain(
        &self,
        event_type: &str,
        aggregate_id: EntityId,
        aggregate_type: &str,
        payload: serde_json::Value,
    ) -> Result<()> {
        let event = DomainEvent {
            id: EntityId::new_v7(),
            event_type: event_type.to_string(),
            aggregate_id,
            aggregate_type: aggregate_type.to_string(),
            payload,
            metadata: HashMap::new(),
            causation_id: None,
            correlation_id: None,
            created_at: Utc::now(),
        };
        self.publish_domain(event).await
    }
}

/// Trait for types that can publish events
#[async_trait]
pub trait CanPublishEvents: Send + Sync {
    fn publisher(&self) -> &EventPublisher;

    async fn publish_activity(&self, event: ActivityEvent) -> Result<()> {
        self.publisher().publish_activity(event).await
    }

    async fn publish_audit(&self, event: AuditEvent) -> Result<()> {
        self.publisher().publish_audit(event).await
    }

    async fn publish_domain(&self, event: DomainEvent) -> Result<()> {
        self.publisher().publish_domain(event).await
    }
}

use std::sync::Arc;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::EventBus;
    use koreos_common::id::EntityId;
    use koreos_domain::activity::{ActivityAction, AuditEventType, AuditOutcome};

    #[tokio::test]
    async fn test_publisher() {
        let bus = Arc::new(EventBus::new(100));
        let publisher = EventPublisher::new(bus.clone());
        let mut receiver = bus.activity_receiver();

        publisher.activity(
            EntityId::new_v7(),
            "Task",
            EntityId::new_v7(),
            ActivityAction::Created,
            EntityId::new_v7(),
        ).await.unwrap();

        let event = receiver.try_recv().unwrap();
        assert_eq!(event.action, ActivityAction::Created);
    }

    #[tokio::test]
    async fn test_audit_publisher() {
        let bus = Arc::new(EventBus::new(100));
        let publisher = EventPublisher::new(bus.clone());
        let mut receiver = bus.audit_receiver();

        publisher.audit(
            EntityId::new_v7(),
            AuditEventType::LoginSuccess,
            EntityId::new_v7(),
            "User",
            "login",
            AuditOutcome::Success,
        ).await.unwrap();

        let event = receiver.try_recv().unwrap();
        assert_eq!(event.event_type, AuditEventType::LoginSuccess);
        assert_eq!(event.outcome, AuditOutcome::Success);
    }
}