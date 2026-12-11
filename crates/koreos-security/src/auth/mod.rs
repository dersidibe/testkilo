//! Authentication service

use koreos_common::{KoreosError, KoreosResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

/// Authentication service
#[derive(Debug)]
pub struct AuthService {
    config: AuthConfig,
    users: Arc<RwLock<HashMap<String, UserRecord>>>,
    tokens: Arc<RwLock<HashMap<String, TokenRecord>>>,
}

impl AuthService {
    pub fn new(config: AuthConfig) -> Self {
        Self {
            config,
            users: Arc::new(RwLock::new(HashMap::new())),
            tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Authenticate with credentials
    pub async fn authenticate(&self, credentials: Credentials) -> KoreosResult<TokenPair> {
        let users = self.users.read().await;
        let user = users.get(&credentials.username)
            .ok_or(KoreosError::InvalidCredentials)?;

        // Verify password
        if !self.verify_password(&credentials.password, &user.password_hash)? {
            return Err(KoreosError::InvalidCredentials);
        }

        // Check if user is active
        if !user.active {
            return Err(KoreosError::UserDisabled);
        }

        // Generate tokens
        let access_token = self.generate_access_token(&user.id)?;
        let refresh_token = self.generate_refresh_token(&user.id)?;

        // Store refresh token
        self.store_refresh_token(&user.id, &refresh_token).await?;

        Ok(TokenPair {
            access_token,
            refresh_token,
            expires_in: self.config.access_token_ttl_seconds,
            token_type: "Bearer".to_string(),
        })
    }

    /// Refresh access token
    pub async fn refresh(&self, refresh_token: &str) -> KoreosResult<TokenPair> {
        let mut tokens = self.tokens.write().await;
        let record = tokens.get(refresh_token)
            .ok_or(KoreosError::InvalidToken)?;

        if record.expires_at < chrono::Utc::now() {
            tokens.remove(refresh_token);
            return Err(KoreosError::TokenExpired);
        }

        // Generate new tokens
        let access_token = self.generate_access_token(&record.user_id)?;
        let new_refresh_token = self.generate_refresh_token(&record.user_id)?;

        // Replace refresh token
        tokens.remove(refresh_token);
        tokens.insert(new_refresh_token.clone(), TokenRecord {
            user_id: record.user_id.clone(),
            expires_at: chrono::Utc::now() + chrono::Duration::seconds(self.config.refresh_token_ttl_seconds as i64),
            created_at: chrono::Utc::now(),
        });

        Ok(TokenPair {
            access_token,
            refresh_token: new_refresh_token,
            expires_in: self.config.access_token_ttl_seconds,
            token_type: "Bearer".to_string(),
        })
    }

    /// Validate access token
    pub async fn validate_token(&self, token: &str) -> KoreosResult<TokenClaims> {
        // TODO: Implement JWT validation
        // This would decode and verify the JWT
        Err(KoreosError::NotImplemented { feature: "JWT validation".to_string() })
    }

    /// Revoke token (logout)
    pub async fn revoke_token(&self, refresh_token: &str) -> KoreosResult<()> {
        self.tokens.write().await.remove(refresh_token);
        Ok(())
    }

    /// Register a new user
    pub async fn register(&self, username: &str, password: &str, email: &str) -> KoreosResult<UserRecord> {
        let mut users = self.users.write().await;
        
        if users.contains_key(username) {
            return Err(KoreosError::UserAlreadyExists { username: username.to_string() });
        }

        let password_hash = self.hash_password(password)?;
        let user = UserRecord {
            id: Uuid::new_v4().to_string(),
            username: username.to_string(),
            email: email.to_string(),
            password_hash,
            active: true,
            roles: vec!["user".to_string()],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            last_login: None,
        };

        users.insert(username.to_string(), user.clone());
        Ok(user)
    }

    /// Get user by ID
    pub async fn get_user(&self, user_id: &str) -> Option<UserRecord> {
        let users = self.users.read().await;
        users.values().find(|u| u.id == user_id).cloned()
    }

    /// Update user password
    pub async fn update_password(&self, user_id: &str, old_password: &str, new_password: &str) -> KoreosResult<()> {
        let mut users = self.users.write().await;
        let user = users.values_mut().find(|u| u.id == user_id)
            .ok_or(KoreosError::UserNotFound { id: user_id.to_string() })?;

        if !self.verify_password(old_password, &user.password_hash)? {
            return Err(KoreosError::InvalidCredentials);
        }

        user.password_hash = self.hash_password(new_password)?;
        user.updated_at = chrono::Utc::now();
        Ok(())
    }

    fn hash_password(&self, password: &str) -> KoreosResult<String> {
        // TODO: Use argon2
        Ok(format!("hashed_{}", password))
    }

    fn verify_password(&self, password: &str, hash: &str) -> KoreosResult<bool> {
        // TODO: Use argon2
        Ok(hash == format!("hashed_{}", password))
    }

    fn generate_access_token(&self, user_id: &str) -> KoreosResult<String> {
        // TODO: Generate JWT
        Ok(format!("access_{}_{}", user_id, Uuid::new_v4()))
    }

    fn generate_refresh_token(&self, user_id: &str) -> KoreosResult<String> {
        Ok(format!("refresh_{}_{}", user_id, Uuid::new_v4()))
    }

    async fn store_refresh_token(&self, user_id: &str, token: &str) -> KoreosResult<()> {
        let mut tokens = self.tokens.write().await;
        tokens.insert(token.to_string(), TokenRecord {
            user_id: user_id.to_string(),
            expires_at: chrono::Utc::now() + chrono::Duration::seconds(self.config.refresh_token_ttl_seconds as i64),
            created_at: chrono::Utc::now(),
        });
        Ok(())
    }
}

/// Authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub access_token_ttl_seconds: u64,
    pub refresh_token_ttl_seconds: u64,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub password_min_length: usize,
    pub max_login_attempts: u32,
    pub lockout_duration_seconds: u64,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            access_token_ttl_seconds: 900, // 15 minutes
            refresh_token_ttl_seconds: 604800, // 7 days
            jwt_secret: "change-me-in-production".to_string(),
            jwt_issuer: "koreos".to_string(),
            jwt_audience: "koreos-api".to_string(),
            password_min_length: 8,
            max_login_attempts: 5,
            lockout_duration_seconds: 900, // 15 minutes
        }
    }
}

/// User credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    pub username: String,
    pub password: String,
}

/// Token pair (access + refresh)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: String,
}

/// JWT token claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String, // user_id
    pub username: String,
    pub roles: Vec<String>,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
    pub aud: String,
}

/// User record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRecord {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub active: bool,
    pub roles: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
}

/// Refresh token record
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TokenRecord {
    user_id: String,
    expires_at: chrono::DateTime<chrono::Utc>,
    created_at: chrono::DateTime<chrono::Utc>,
}