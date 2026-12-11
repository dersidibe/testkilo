//! Event Handler
//!
//! Trait and base implementations for event handlers.

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_domain::activity::{ActivityEvent, AuditEvent, DomainEvent};
use std::sync::Arc;

/// Event handler trait
#[async_trait]
pub trait EventHandler: Send + Sync {
    /// Unique handler identifier
    fn id(&self) -> &str;

    /// Event types this handler can process
    fn event_types(&self) -> Vec<String>;

    /// Handle an activity event
    async fn handle_activity(&self, event: &ActivityEvent) -> Result<()> {
        let _ = event;
        Ok(())
    }

    /// Handle an audit event
    async fn handle_audit(&self, event: &AuditEvent) -> Result<()> {
        let _ = event;
        Ok(())
    }

    /// Handle a domain event
    async fn handle_domain(&self, event: &DomainEvent) -> Result<()> {
        let _ = event;
        Ok(())
    }

    /// Generic handle method for dynamic dispatch
    async fn handle(&self, event: &(dyn std::any::Any + Send + Sync)) -> Result<()> {
        // Try to downcast to known event types
        if let Some(activity) = event.downcast_ref::<ActivityEvent>() {
            return self.handle_activity(activity).await;
        }
        if let Some(audit) = event.downcast_ref::<AuditEvent>() {
            return self.handle_audit(audit).await;
        }
        if let Some(domain) = event.downcast_ref::<DomainEvent>() {
            return self.handle_domain(domain).await;
        }
        Ok(())
    }

    /// Priority for handler execution (higher = earlier)
    fn priority(&self) -> i32 {
        0
    }

    /// Whether this handler should run asynchronously
    fn is_async(&self) -> bool {
        true
    }
}

/// Base event handler with common functionality
pub struct BaseEventHandler {
    id: String,
    event_types: Vec<String>,
    priority: i32,
}

impl BaseEventHandler {
    pub fn new(id: impl Into<String>, event_types: Vec<String>) -> Self {
        Self {
            id: id.into(),
            event_types,
            priority: 0,
        }
    }

    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }
}

#[async_trait]
impl EventHandler for BaseEventHandler {
    fn id(&self) -> &str {
        &self.id
    }

    fn event_types(&self) -> Vec<String> {
        self.event_types.clone()
    }

    fn priority(&self) -> i32 {
        self.priority
    }
}

/// Function-based event handler
pub struct FunctionEventHandler<F>
where
    F: Fn(&(dyn std::any::Any + Send + Sync)) -> Result<()> + Send + Sync,
{
    id: String,
    event_types: Vec<String>,
    handler: F,
}

impl<F> FunctionEventHandler<F>
where
    F: Fn(&(dyn std::any::Any + Send + Sync)) -> Result<()> + Send + Sync,
{
    pub fn new(id: impl Into<String>, event_types: Vec<String>, handler: F) -> Self {
        Self {
            id: id.into(),
            event_types,
            handler,
        }
    }
}

#[async_trait]
impl<F> EventHandler for FunctionEventHandler<F>
where
    F: Fn(&(dyn std::any::Any + Send + Sync)) -> Result<()> + Send + Sync,
{
    fn id(&self) -> &str {
        &self.id
    }

    fn event_types(&self) -> Vec<String> {
        self.event_types.clone()
    }

    async fn handle(&self, event: &(dyn std::any::Any + Send + Sync)) -> Result<()> {
        (self.handler)(event)
    }
}

/// Composite handler that runs multiple handlers
pub struct CompositeEventHandler {
    handlers: Vec<Arc<dyn EventHandler>>,
}

impl CompositeEventHandler {
    pub fn new(handlers: Vec<Arc<dyn EventHandler>>) -> Self {
        Self { handlers }
    }

    pub fn add_handler(&mut self, handler: Arc<dyn EventHandler>) {
        self.handlers.push(handler);
    }
}

#[async_trait]
impl EventHandler for CompositeEventHandler {
    fn id(&self) -> &str {
        "composite"
    }

    fn event_types(&self) -> Vec<String> {
        self.handlers.iter().flat_map(|h| h.event_types()).collect()
    }

    async fn handle(&self, event: &(dyn std::any::Any + Send + Sync)) -> Result<()> {
        for handler in &self.handlers {
            handler.handle(event).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koreos_common::error::Result;
    use koreos_domain::activity::ActivityEvent;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_base_handler() {
        let handler = BaseEventHandler::new("test-handler", vec!["test".to_string()]);
        assert_eq!(handler.id(), "test-handler");
        assert_eq!(handler.event_types(), vec!["test"]);
    }

    #[tokio::test]
    async fn test_function_handler() {
        let called = Arc::new(std::sync::Mutex::new(false));
        let called_clone = called.clone();
        
        let handler = FunctionEventHandler::new(
            "function-handler",
            vec!["test".to_string()],
            move |_event| {
                *called_clone.lock().unwrap() = true;
                Ok(())
            },
        );

        let event = ActivityEvent {
            id: Default::default(),
            workspace_id: Default::default(),
            project_id: None,
            entity_type: "Test".to_string(),
            entity_id: Default::default(),
            action: Default::default(),
            actor_id: Default::default(),
            changes: Default::default(),
            metadata: Default::default(),
            created_at: Default::default(),
        };

        handler.handle(&event).await.unwrap();
        assert!(*called.lock().unwrap());
    }
}