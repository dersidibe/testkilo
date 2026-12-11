//! Session management

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Session manager
#[derive(Debug)]
pub struct SessionManager {
    config: SessionConfig,
    sessions: Arc<RwLock<HashMap<String, Session>>>,
    user_sessions: Arc<RwLock<HashMap<String, Vec<String>>>>, // user_id -> session_ids
}

impl SessionManager {
    pub fn new(config: SessionConfig) -> Self {
        Self {
            config,
            sessions: Arc::new(RwLock::new(HashMap::new())),
            user_sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create a new session
    pub async fn create_session(&self, user_id: &str, metadata: SessionMetadata) -> KoreosResult<Session> {
        let session_id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now();
        
        let session = Session {
            id: session_id.clone(),
            user_id: user_id.to_string(),
            created_at: now,
            last_activity: now,
            expires_at: now + chrono::Duration::seconds(self.config.session_ttl_seconds as i64),
            metadata,
            active: true,
            ip_address: None,
            user_agent: None,
        };

        // Store session
        self.sessions.write().await.insert(session_id.clone(), session.clone());
        
        // Track user sessions
        self.user_sessions.write().await
            .entry(user_id.to_string())
            .or_default()
            .push(session_id);

        // Enforce max sessions per user
        self.enforce_max_sessions(user_id).await;

        Ok(session)
    }

    /// Get session by ID
    pub async fn get_session(&self, session_id: &str) -> Option<Session> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            if session.active && session.expires_at > chrono::Utc::now() {
                session.last_activity = chrono::Utc::now();
                Some(session.clone())
            } else {
                // Session expired
                session.active = false;
                None
            }
        } else {
            None
        }
    }

    /// Update session activity
    pub async fn update_activity(&self, session_id: &str) -> KoreosResult<()> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            if session.active {
                session.last_activity = chrono::Utc::now();
                session.expires_at = chrono::Utc::now() + chrono::Duration::seconds(self.config.session_ttl_seconds as i64);
                Ok(())
            } else {
                Err(KoreosError::SessionNotFound { id: session_id.to_string() })
            }
        } else {
            Err(KoreosError::SessionNotFound { id: session_id.to_string() })
        }
    }

    /// Update session metadata
    pub async fn update_metadata(&self, session_id: &str, metadata: SessionMetadata) -> KoreosResult<()> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.metadata = metadata;
            Ok(())
        } else {
            Err(KoreosError::SessionNotFound { id: session_id.to_string() })
        }
    }

    /// Revoke a session
    pub async fn revoke_session(&self, session_id: &str) -> KoreosResult<()> {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.active = false;
            // Remove from user sessions
            let mut user_sessions = self.user_sessions.write().await;
            if let Some(sessions_list) = user_sessions.get_mut(&session.user_id) {
                sessions_list.retain(|id| id != session_id);
            }
            Ok(())
        } else {
            Err(KoreosError::SessionNotFound { id: session_id.to_string() })
        }
    }

    /// Revoke all sessions for a user
    pub async fn revoke_user_sessions(&self, user_id: &str) -> KoreosResult<()> {
        let mut user_sessions = self.user_sessions.write().await;
        if let Some(session_ids) = user_sessions.remove(user_id) {
            let mut sessions = self.sessions.write().await;
            for session_id in session_ids {
                if let Some(session) = sessions.get_mut(&session_id) {
                    session.active = false;
                }
            }
        }
        Ok(())
    }

    /// Get all active sessions for a user
    pub async fn get_user_sessions(&self, user_id: &str) -> Vec<Session> {
        let user_sessions = self.user_sessions.read().await;
        let sessions = self.sessions.read().await;
        
        user_sessions.get(user_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| sessions.get(id))
                    .filter(|s| s.active && s.expires_at > chrono::Utc::now())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Clean up expired sessions
    pub async fn cleanup_expired(&self) -> usize {
        let mut sessions = self.sessions.write().await;
        let mut user_sessions = self.user_sessions.write().await;
        let now = chrono::Utc::now();
        
        let expired_ids: Vec<String> = sessions.iter()
            .filter(|(_, s)| !s.active || s.expires_at <= now)
            .map(|(id, _)| id.clone())
            .collect();

        let count = expired_ids.len();
        
        for id in &expired_ids {
            if let Some(session) = sessions.remove(id) {
                if let Some(user_list) = user_sessions.get_mut(&session.user_id) {
                    user_list.retain(|sid| sid != id);
                }
            }
        }

        count
    }

    async fn enforce_max_sessions(&self, user_id: &str) {
        let mut user_sessions = self.user_sessions.write().await;
        let mut sessions = self.sessions.write().await;
        
        if let Some(session_ids) = user_sessions.get_mut(user_id) {
            while session_ids.len() > self.config.max_sessions_per_user {
                if let Some(oldest_id) = session_ids.first().cloned() {
                    session_ids.retain(|id| id != &oldest_id);
                    if let Some(session) = sessions.get_mut(&oldest_id) {
                        session.active = false;
                    }
                } else {
                    break;
                }
            }
        }
    }
}

/// Session configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub session_ttl_seconds: u64,
    pub max_sessions_per_user: usize,
    pub extend_on_activity: bool,
    pub secure_cookies: bool,
    pub same_site: SameSitePolicy,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            session_ttl_seconds: 86400, // 24 hours
            max_sessions_per_user: 10,
            extend_on_activity: true,
            secure_cookies: true,
            same_site: SameSitePolicy::Lax,
        }
    }
}

/// Same-site cookie policy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SameSitePolicy {
    Strict,
    Lax,
    None,
}

/// Session data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_activity: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub metadata: SessionMetadata,
    pub active: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl Session {
    pub fn is_expired(&self) -> bool {
        self.expires_at <= chrono::Utc::now()
    }

    pub fn remaining_ttl(&self) -> chrono::Duration {
        self.expires_at - chrono::Utc::now()
    }
}

/// Session metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionMetadata {
    pub workspace_id: Option<String>,
    pub project_id: Option<String>,
    pub preferences: HashMap<String, serde_json::Value>,
    pub device_info: Option<DeviceInfo>,
}

/// Device information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_id: String,
    pub device_type: DeviceType,
    pub os: String,
    pub browser: String,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

/// Device types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceType {
    Desktop,
    Mobile,
    Tablet,
    Unknown,
}