//! Messaging Infrastructure
//!
//! Message broker implementations for Redis and in-memory.

use async_trait::async_trait;
use koreos_common::error::Result;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tracing::{debug, warn};

/// Message broker trait
#[async_trait]
pub trait MessageBroker: Send + Sync {
    /// Publish a message to a topic
    async fn publish<T: Serialize + Send>(&self, topic: &str, message: &T) -> Result<()>;

    /// Subscribe to a topic
    async fn subscribe<T: DeserializeOwned + Send + 'static>(&self, topic: &str) -> Result<broadcast::Receiver<T>>;

    /// Request-reply pattern
    async fn request<T: Serialize + Send, R: DeserializeOwned + Send>(
        &self,
        topic: &str,
        request: &T,
        timeout: std::time::Duration,
    ) -> Result<R>;

    /// Register a request handler
    async fn register_handler<T: DeserializeOwned + Send + 'static, R: Serialize + Send>(
        &self,
        topic: &str,
        handler: Arc<dyn Fn(T) -> Result<R> + Send + Sync>,
    ) -> Result<()>;
}

/// In-memory message broker
pub struct InMemoryMessageBroker {
    topics: Arc<RwLock<HashMap<String, broadcast::Sender<serde_json::Value>>>>,
    handlers: Arc<RwLock<HashMap<String, Box<dyn Fn(serde_json::Value) -> Result<serde_json::Value> + Send + Sync>>>>,
}

impl InMemoryMessageBroker {
    pub fn new() -> Self {
        Self {
            topics: Arc::new(RwLock::new(HashMap::new())),
            handlers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn get_or_create_sender(&self, topic: &str) -> broadcast::Sender<serde_json::Value> {
        let topics = self.topics.clone();
        let topic = topic.to_string();
        
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                let mut topics = topics.write().await;
                topics.entry(topic.clone()).or_insert_with(|| broadcast::channel(1000).0).clone()
            })
        })
    }
}

#[async_trait]
impl MessageBroker for InMemoryMessageBroker {
    async fn publish<T: Serialize + Send>(&self, topic: &str, message: &T) -> Result<()> {
        let sender = self.get_or_create_sender(topic);
        let value = serde_json::to_value(message)?;
        
        if sender.receiver_count() > 0 {
            let _ = sender.send(value);
        }
        
        Ok(())
    }

    async fn subscribe<T: DeserializeOwned + Send + 'static>(&self, topic: &str) -> Result<broadcast::Receiver<T>> {
        let sender = self.get_or_create_sender(topic);
        let receiver = sender.subscribe();
        
        // Convert receiver type
        let (tx, rx) = broadcast::channel(1000);
        
        tokio::spawn(async move {
            let mut receiver = receiver;
            while let Ok(value) = receiver.recv().await {
                if let Ok(typed) = serde_json::from_value::<T>(value) {
                    let _ = tx.send(typed);
                }
            }
        });
        
        Ok(rx)
    }

    async fn request<T: Serialize + Send, R: DeserializeOwned + Send>(
        &self,
        topic: &str,
        request: &T,
        timeout: std::time::Duration,
    ) -> Result<R> {
        let handlers = self.handlers.read().await;
        
        if let Some(handler) = handlers.get(topic) {
            let value = serde_json::to_value(request)?;
            let response = handler(value)?;
            Ok(serde_json::from_value(response)?)
        } else {
            Err(koreos_common::error::Error::NotFound {
                entity_type: "handler".to_string(),
                id: topic.to_string(),
            })
        }
    }

    async fn register_handler<T: DeserializeOwned + Send + 'static, R: Serialize + Send>(
        &self,
        topic: &str,
        handler: Arc<dyn Fn(T) -> Result<R> + Send + Sync>,
    ) -> Result<()> {
        let mut handlers = self.handlers.write().await;
        let topic = topic.to_string();
        
        let wrapped = Arc::new(move |value: serde_json::Value| -> Result<serde_json::Value> {
            let typed: T = serde_json::from_value(value)?;
            let result = handler(typed)?;
            Ok(serde_json::to_value(result)?)
        });
        
        handlers.insert(topic, wrapped);
        Ok(())
    }
}

/// Redis message broker
pub struct RedisMessageBroker {
    client: redis::Client,
    connection_manager: deadpool_redis::Pool,
}

impl RedisMessageBroker {
    pub fn new(redis_url: &str) -> Result<Self> {
        let client = redis::Client::open(redis_url)?;
        let cfg = deadpool_redis::Config::from_url(redis_url);
        let connection_manager = cfg.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
        
        Ok(Self {
            client,
            connection_manager,
        })
    }
}

#[async_trait]
impl MessageBroker for RedisMessageBroker {
    async fn publish<T: Serialize + Send>(&self, topic: &str, message: &T) -> Result<()> {
        let mut conn = self.connection_manager.get().await?;
        let value = serde_json::to_string(message)?;
        
        redis::cmd("PUBLISH")
            .arg(topic)
            .arg(&value)
            .query_async(&mut conn)
            .await?;
        
        Ok(())
    }

    async fn subscribe<T: DeserializeOwned + Send + 'static>(&self, topic: &str) -> Result<broadcast::Receiver<T>> {
        let mut conn = self.connection_manager.get().await?;
        let (tx, rx) = broadcast::channel(1000);
        
        let mut pubsub = redis::cmd("SUBSCRIBE").arg(topic).query_async::<_, redis::aio::PubSub>(&mut conn).await?;
        
        tokio::spawn(async move {
            while let Some(msg) = pubsub.on_message().next().await {
                if let Ok(payload) = msg.get_payload::<String>() {
                    if let Ok(value) = serde_json::from_str::<T>(&payload) {
                        let _ = tx.send(value);
                    }
                }
            }
        });
        
        Ok(rx)
    }

    async fn request<T: Serialize + Send, R: DeserializeOwned + Send>(
        &self,
        topic: &str,
        request: &T,
        timeout: std::time::Duration,
    ) -> Result<R> {
        let mut conn = self.connection_manager.get().await?;
        let request_id = uuid::Uuid::new_v4().to_string();
        let reply_topic = format!("{}:reply:{}", topic, request_id);
        
        // Subscribe to reply
        let mut pubsub = redis::cmd("SUBSCRIBE").arg(&reply_topic).query_async::<_, redis::aio::PubSub>(&mut conn).await?;
        
        // Send request
        let request_envelope = serde_json::json!({
            "request_id": request_id,
            "reply_to": reply_topic,
            "payload": request,
        });
        
        redis::cmd("PUBLISH")
            .arg(topic)
            .arg(serde_json::to_string(&request_envelope)?)
            .query_async(&mut conn)
            .await?;
        
        // Wait for reply with timeout
        let reply = tokio::time::timeout(timeout, async {
            while let Some(msg) = pubsub.on_message().next().await {
                if let Ok(payload) = msg.get_payload::<String>() {
                    if let Ok(envelope) = serde_json::from_str::<serde_json::Value>(&payload) {
                        if envelope["request_id"] == request_id {
                            return Ok(serde_json::from_value(envelope["payload"].clone())?);
                        }
                    }
                }
            }
            Err(koreos_common::error::Error::Timeout {
                operation: "request-reply".to_string(),
                timeout_seconds: timeout.as_secs(),
            })
        }).await??;
        
        Ok(reply)
    }

    async fn register_handler<T: DeserializeOwned + Send + 'static, R: Serialize + Send>(
        &self,
        topic: &str,
        handler: Arc<dyn Fn(T) -> Result<R> + Send + Sync>,
    ) -> Result<()> {
        let client = self.client.clone();
        let topic = topic.to_string();
        
        tokio::spawn(async move {
            let mut conn = client.get_async_connection().await.unwrap();
            let mut pubsub = redis::cmd("SUBSCRIBE").arg(&topic).query_async::<_, redis::aio::PubSub>(&mut conn).await.unwrap();
            
            while let Some(msg) = pubsub.on_message().next().await {
                if let Ok(payload) = msg.get_payload::<String>() {
                    if let Ok(envelope) = serde_json::from_str::<serde_json::Value>(&payload) {
                        if let Some(request_id) = envelope["request_id"].as_str() {
                            if let Some(reply_to) = envelope["reply_to"].as_str() {
                                if let Ok(request) = serde_json::from_value::<T>(envelope["payload"].clone()) {
                                    match handler(request) {
                                        Ok(response) => {
                                            let response_envelope = serde_json::json!({
                                                "request_id": request_id,
                                                "payload": response,
                                            });
                                            let _ = redis::cmd("PUBLISH")
                                                .arg(reply_to)
                                                .arg(serde_json::to_string(&response_envelope).unwrap())
                                                .query_async(&mut conn)
                                                .await;
                                        }
                                        Err(e) => {
                                            let error_envelope = serde_json::json!({
                                                "request_id": request_id,
                                                "error": e.to_string(),
                                            });
                                            let _ = redis::cmd("PUBLISH")
                                                .arg(reply_to)
                                                .arg(serde_json::to_string(&error_envelope).unwrap())
                                                .query_async(&mut conn)
                                                .await;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        
        Ok(())
    }
}

impl Default for InMemoryMessageBroker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::Duration;

    #[tokio::test]
    async fn test_in_memory_pubsub() {
        let broker = InMemoryMessageBroker::new();
        let mut receiver = broker.subscribe::<String>("test-topic").await.unwrap();
        
        broker.publish("test-topic", &"hello".to_string()).await.unwrap();
        
        let msg = tokio::time::timeout(Duration::from_millis(100), receiver.recv()).await;
        assert!(msg.is_ok());
        assert_eq!(msg.unwrap().unwrap(), "hello");
    }

    #[tokio::test]
    async fn test_in_memory_request_reply() {
        let broker = InMemoryMessageBroker::new();
        
        broker.register_handler("echo", Arc::new(|msg: String| -> Result<String> {
            Ok(format!("echo: {}", msg))
        })).await.unwrap();
        
        let response: String = broker.request("echo", &"hello".to_string(), Duration::from_secs(1)).await.unwrap();
        assert_eq!(response, "echo: hello");
    }
}