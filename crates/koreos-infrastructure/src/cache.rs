//! Cache Infrastructure
//!
//! Caching implementations for Redis and in-memory.

use async_trait::async_trait;
use koreos_common::error::Result;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, warn};

/// Cache trait
#[async_trait]
pub trait Cache: Send + Sync {
    /// Get a value by key
    async fn get<T: DeserializeOwned + Send>(&self, key: &str) -> Result<Option<T>>;

    /// Set a value with TTL
    async fn set<T: Serialize + Send>(&self, key: &str, value: &T, ttl: Duration) -> Result<()>;

    /// Delete a key
    async fn delete(&self, key: &str) -> Result<()>;

    /// Check if key exists
    async fn exists(&self, key: &str) -> Result<bool>;

    /// Increment a counter
    async fn increment(&self, key: &str, delta: i64) -> Result<i64>;

    /// Set expiration on a key
    async fn expire(&self, key: &str, ttl: Duration) -> Result<()>;

    /// Get multiple keys
    async fn get_multi<T: DeserializeOwned + Send>(&self, keys: &[&str]) -> Result<Vec<Option<T>>>;

    /// Set multiple keys
    async fn set_multi<T: Serialize + Send>(&self, items: &[(&str, &T, Duration)]) -> Result<()>;

    /// Clear all keys matching pattern
    async fn clear_pattern(&self, pattern: &str) -> Result<()>;

    /// Get TTL for a key
    async fn ttl(&self, key: &str) -> Result<Option<Duration>>;
}

/// Redis cache implementation
pub struct RedisCache {
    client: redis::Client,
    connection_manager: deadpool_redis::Pool,
    key_prefix: String,
}

impl RedisCache {
    /// Create a new Redis cache
    pub fn new(redis_url: &str, key_prefix: Option<String>) -> Result<Self> {
        let client = redis::Client::open(redis_url)?;
        let cfg = deadpool_redis::Config::from_url(redis_url);
        let connection_manager = cfg.create_pool(Some(deadpool_redis::Runtime::Tokio1))?;
        
        Ok(Self {
            client,
            connection_manager,
            key_prefix: key_prefix.unwrap_or_else(|| "koreos:".to_string()),
        })
    }

    fn prefix_key(&self, key: &str) -> String {
        format!("{}{}", self.key_prefix, key)
    }
}

#[async_trait]
impl Cache for RedisCache {
    async fn get<T: DeserializeOwned + Send>(&self, key: &str) -> Result<Option<T>> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        let value: Option<String> = redis::cmd("GET").arg(&prefixed).query_async(&mut conn).await?;
        
        match value {
            Some(v) => Ok(Some(serde_json::from_str(&v)?)),
            None => Ok(None),
        }
    }

    async fn set<T: Serialize + Send>(&self, key: &str, value: &T, ttl: Duration) -> Result<()> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        let serialized = serde_json::to_string(value)?;
        
        redis::cmd("SETEX")
            .arg(&prefixed)
            .arg(ttl.as_secs())
            .arg(&serialized)
            .query_async(&mut conn)
            .await?;
        
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        
        redis::cmd("DEL").arg(&prefixed).query_async(&mut conn).await?;
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        
        let exists: bool = redis::cmd("EXISTS").arg(&prefixed).query_async(&mut conn).await?;
        Ok(exists)
    }

    async fn increment(&self, key: &str, delta: i64) -> Result<i64> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        
        let value: i64 = redis::cmd("INCRBY").arg(&prefixed).arg(delta).query_async(&mut conn).await?;
        Ok(value)
    }

    async fn expire(&self, key: &str, ttl: Duration) -> Result<()> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        
        redis::cmd("EXPIRE").arg(&prefixed).arg(ttl.as_secs()).query_async(&mut conn).await?;
        Ok(())
    }

    async fn get_multi<T: DeserializeOwned + Send>(&self, keys: &[&str]) -> Result<Vec<Option<T>>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }

        let mut conn = self.connection_manager.get().await?;
        let prefixed_keys: Vec<String> = keys.iter().map(|k| self.prefix_key(k)).collect();
        
        let values: Vec<Option<String>> = redis::cmd("MGET")
            .arg(&prefixed_keys)
            .query_async(&mut conn)
            .await?;

        let mut results = Vec::with_capacity(keys.len());
        for value in values {
            match value {
                Some(v) => results.push(Some(serde_json::from_str(&v)?)),
                None => results.push(None),
            }
        }
        Ok(results)
    }

    async fn set_multi<T: Serialize + Send>(&self, items: &[(&str, &T, Duration)]) -> Result<()> {
        if items.is_empty() {
            return Ok(());
        }

        let mut conn = self.connection_manager.get().await?;
        let mut pipe = redis::pipe();
        
        for (key, value, ttl) in items {
            let prefixed = self.prefix_key(key);
            let serialized = serde_json::to_string(value)?;
            pipe.cmd("SETEX").arg(&prefixed).arg(ttl.as_secs()).arg(&serialized).ignore();
        }
        
        pipe.query_async(&mut conn).await?;
        Ok(())
    }

    async fn clear_pattern(&self, pattern: &str) -> Result<()> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed_pattern = self.prefix_key(pattern);
        
        let mut cursor = 0;
        loop {
            let (new_cursor, keys): (u64, Vec<String>) = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(&prefixed_pattern)
                .arg("COUNT")
                .arg(100)
                .query_async(&mut conn)
                .await?;
            
            cursor = new_cursor;
            
            if !keys.is_empty() {
                redis::cmd("DEL").arg(&keys).query_async(&mut conn).await?;
            }
            
            if cursor == 0 {
                break;
            }
        }
        
        Ok(())
    }

    async fn ttl(&self, key: &str) -> Result<Option<Duration>> {
        let mut conn = self.connection_manager.get().await?;
        let prefixed = self.prefix_key(key);
        
        let ttl: i64 = redis::cmd("TTL").arg(&prefixed).query_async(&mut conn).await?;
        
        if ttl < 0 {
            Ok(None)
        } else {
            Ok(Some(Duration::from_secs(ttl as u64)))
        }
    }
}

/// In-memory cache implementation
pub struct MemoryCache {
    data: Arc<RwLock<HashMap<String, CacheEntry>>>,
    default_ttl: Duration,
}

#[derive(Clone)]
struct CacheEntry {
    value: serde_json::Value,
    expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl MemoryCache {
    /// Create a new memory cache
    pub fn new(default_ttl: Duration) -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            default_ttl,
        }
    }

    /// Clean up expired entries
    pub async fn cleanup(&self) {
        let mut data = self.data.write().await;
        let now = chrono::Utc::now();
        data.retain(|_, entry| {
            entry.expires_at.map_or(true, |exp| exp > now)
        });
    }
}

#[async_trait]
impl Cache for MemoryCache {
    async fn get<T: DeserializeOwned + Send>(&self, key: &str) -> Result<Option<T>> {
        let data = self.data.read().await;
        if let Some(entry) = data.get(key) {
            if let Some(expires_at) = entry.expires_at {
                if expires_at <= chrono::Utc::now() {
                    return Ok(None);
                }
            }
            Ok(Some(serde_json::from_value(entry.value.clone())?))
        } else {
            Ok(None)
        }
    }

    async fn set<T: Serialize + Send>(&self, key: &str, value: &T, ttl: Duration) -> Result<()> {
        let mut data = self.data.write().await;
        let expires_at = if ttl.as_secs() > 0 {
            Some(chrono::Utc::now() + chrono::Duration::from_std(ttl).unwrap_or_default())
        } else {
            None
        };
        
        data.insert(key.to_string(), CacheEntry {
            value: serde_json::to_value(value)?,
            expires_at,
        });
        Ok(())
    }

    async fn delete(&self, key: &str) -> Result<()> {
        let mut data = self.data.write().await;
        data.remove(key);
        Ok(())
    }

    async fn exists(&self, key: &str) -> Result<bool> {
        let data = self.data.read().await;
        if let Some(entry) = data.get(key) {
            if let Some(expires_at) = entry.expires_at {
                Ok(expires_at > chrono::Utc::now())
            } else {
                Ok(true)
            }
        } else {
            Ok(false)
        }
    }

    async fn increment(&self, key: &str, delta: i64) -> Result<i64> {
        let mut data = self.data.write().await;
        let entry = data.entry(key.to_string()).or_insert(CacheEntry {
            value: serde_json::Value::Number(serde_json::Number::from(0)),
            expires_at: None,
        });
        
        let current = entry.value.as_i64().unwrap_or(0);
        let new_value = current + delta;
        entry.value = serde_json::Value::Number(serde_json::Number::from(new_value));
        Ok(new_value)
    }

    async fn expire(&self, key: &str, ttl: Duration) -> Result<()> {
        let mut data = self.data.write().await;
        if let Some(entry) = data.get_mut(key) {
            entry.expires_at = if ttl.as_secs() > 0 {
                Some(chrono::Utc::now() + chrono::Duration::from_std(ttl).unwrap_or_default())
            } else {
                None
            };
        }
        Ok(())
    }

    async fn get_multi<T: DeserializeOwned + Send>(&self, keys: &[&str]) -> Result<Vec<Option<T>>> {
        let data = self.data.read().await;
        let mut results = Vec::with_capacity(keys.len());
        
        for key in keys {
            if let Some(entry) = data.get(*key) {
                if let Some(expires_at) = entry.expires_at {
                    if expires_at <= chrono::Utc::now() {
                        results.push(None);
                        continue;
                    }
                }
                results.push(Some(serde_json::from_value(entry.value.clone())?));
            } else {
                results.push(None);
            }
        }
        Ok(results)
    }

    async fn set_multi<T: Serialize + Send>(&self, items: &[(&str, &T, Duration)]) -> Result<()> {
        let mut data = self.data.write().await;
        for (key, value, ttl) in items {
            let expires_at = if ttl.as_secs() > 0 {
                Some(chrono::Utc::now() + chrono::Duration::from_std(ttl).unwrap_or_default())
            } else {
                None
            };
            
            data.insert(key.to_string(), CacheEntry {
                value: serde_json::to_value(value)?,
                expires_at,
            });
        }
        Ok(())
    }

    async fn clear_pattern(&self, pattern: &str) -> Result<()> {
        let mut data = self.data.write().await;
        let regex_pattern = pattern.replace('*', ".*");
        let regex = regex::Regex::new(&regex_pattern).map_err(|e| koreos_common::error::Error::Internal {
            message: format!("Invalid pattern: {}", e),
        })?;
        
        data.retain(|key, _| !regex.is_match(key));
        Ok(())
    }

    async fn ttl(&self, key: &str) -> Result<Option<Duration>> {
        let data = self.data.read().await;
        if let Some(entry) = data.get(key) {
            if let Some(expires_at) = entry.expires_at {
                let now = chrono::Utc::now();
                if expires_at > now {
                    let duration = expires_at - now;
                    Ok(Some(Duration::from_secs(duration.num_seconds() as u64)))
                } else {
                    Ok(None)
                }
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }
}

/// Cache manager for multiple cache backends
pub struct CacheManager {
    primary: Arc<dyn Cache>,
    secondary: Option<Arc<dyn Cache>>,
}

impl CacheManager {
    pub fn new(primary: Arc<dyn Cache>) -> Self {
        Self {
            primary,
            secondary: None,
        }
    }

    pub fn with_secondary(mut self, secondary: Arc<dyn Cache>) -> Self {
        self.secondary = Some(secondary);
        self
    }

    pub async fn get<T: DeserializeOwned + Send>(&self, key: &str) -> Result<Option<T>> {
        // Try primary first
        if let Some(value) = self.primary.get(key).await? {
            return Ok(Some(value));
        }

        // Try secondary
        if let Some(secondary) = &self.secondary {
            if let Some(value) = secondary.get(key).await? {
                // Promote to primary
                let _ = self.primary.set(key, &value, Duration::from_secs(300)).await;
                return Ok(Some(value));
            }
        }

        Ok(None)
    }

    pub async fn set<T: Serialize + Send>(&self, key: &str, value: &T, ttl: Duration) -> Result<()> {
        self.primary.set(key, value, ttl).await?;
        
        if let Some(secondary) = &self.secondary {
            let _ = secondary.set(key, value, ttl).await;
        }
        
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        self.primary.delete(key).await?;
        
        if let Some(secondary) = &self.secondary {
            let _ = secondary.delete(key).await;
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn test_memory_cache() {
        let cache = MemoryCache::new(Duration::from_secs(60));
        
        cache.set("key1", &"value1", Duration::from_secs(10)).await.unwrap();
        let value: Option<String> = cache.get("key1").await.unwrap();
        assert_eq!(value, Some("value1".to_string()));
        
        cache.delete("key1").await.unwrap();
        let value: Option<String> = cache.get("key1").await.unwrap();
        assert_eq!(value, None);
    }

    #[tokio::test]
    async fn test_memory_cache_increment() {
        let cache = MemoryCache::new(Duration::from_secs(60));
        
        let val = cache.increment("counter", 1).await.unwrap();
        assert_eq!(val, 1);
        
        let val = cache.increment("counter", 5).await.unwrap();
        assert_eq!(val, 6);
    }

    #[tokio::test]
    async fn test_memory_cache_expiration() {
        let cache = MemoryCache::new(Duration::from_secs(1));
        
        cache.set("key1", &"value1", Duration::from_millis(50)).await.unwrap();
        let value: Option<String> = cache.get("key1").await.unwrap();
        assert_eq!(value, Some("value1".to_string()));
        
        tokio::time::sleep(Duration::from_millis(100)).await;
        let value: Option<String> = cache.get("key1").await.unwrap();
        assert_eq!(value, None);
    }
}