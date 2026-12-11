//! User Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, UserId};
use koreos_domain::user::{User, UserPreferences, UserProfile, UserRole};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait UserRepositoryTrait: Send + Sync {
    async fn create(&self, user: &User) -> Result<()>;
    async fn get(&self, id: &UserId) -> Result<Option<User>>;
    async fn get_by_email(&self, email: &str) -> Result<Option<User>>;
    async fn get_by_username(&self, username: &str) -> Result<Option<User>>;
    async fn list(&self) -> Result<Vec<User>>;
    async fn update(&self, user: &User) -> Result<()>;
    async fn delete(&self, id: &UserId) -> Result<()>;
}

pub struct UserRepository {
    base: BaseRepository,
}

impl UserRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            base: BaseRepository::new(pool),
        }
    }

    fn pool(&self) -> &SqlitePool {
        self.base.pool().as_pool()
    }
}

#[async_trait]
impl UserRepositoryTrait for UserRepository {
    async fn create(&self, user: &User) -> Result<()> {
        let profile_json = serde_json::to_string(&user.profile)?;
        let preferences_json = serde_json::to_string(&user.preferences)?;
        let roles_json = serde_json::to_string(&user.roles)?;

        query(
            r#"
            INSERT INTO users (
                id, email, username, display_name, avatar_url,
                profile, preferences, roles,
                is_active, is_verified, last_login_at,
                created_at, updated_at, deleted_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(user.id.to_string())
        .bind(&user.email)
        .bind(&user.username)
        .bind(&user.display_name)
        .bind(&user.avatar_url)
        .bind(&profile_json)
        .bind(&preferences_json)
        .bind(&roles_json)
        .bind(user.is_active)
        .bind(user.is_verified)
        .bind(user.last_login_at)
        .bind(user.created_at)
        .bind(user.updated_at)
        .bind(user.deleted_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get(&self, id: &UserId) -> Result<Option<User>> {
        let row = query_as::<_, UserRow>(
            r#"
            SELECT id, email, username, display_name, avatar_url,
                   profile, preferences, roles,
                   is_active, is_verified, last_login_at,
                   created_at, updated_at, deleted_at
            FROM users
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn get_by_email(&self, email: &str) -> Result<Option<User>> {
        let row = query_as::<_, UserRow>(
            r#"
            SELECT id, email, username, display_name, avatar_url,
                   profile, preferences, roles,
                   is_active, is_verified, last_login_at,
                   created_at, updated_at, deleted_at
            FROM users
            WHERE email = ? AND deleted_at IS NULL
            "#,
        )
        .bind(email)
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn get_by_username(&self, username: &str) -> Result<Option<User>> {
        let row = query_as::<_, UserRow>(
            r#"
            SELECT id, email, username, display_name, avatar_url,
                   profile, preferences, roles,
                   is_active, is_verified, last_login_at,
                   created_at, updated_at, deleted_at
            FROM users
            WHERE username = ? AND deleted_at IS NULL
            "#,
        )
        .bind(username)
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn list(&self) -> Result<Vec<User>> {
        let rows = query_as::<_, UserRow>(
            r#"
            SELECT id, email, username, display_name, avatar_url,
                   profile, preferences, roles,
                   is_active, is_verified, last_login_at,
                   created_at, updated_at, deleted_at
            FROM users
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
            "#
        )
        .fetch_all(self.pool())
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn update(&self, user: &User) -> Result<()> {
        let profile_json = serde_json::to_string(&user.profile)?;
        let preferences_json = serde_json::to_string(&user.preferences)?;
        let roles_json = serde_json::to_string(&user.roles)?;

        query(
            r#"
            UPDATE users
            SET email = ?, username = ?, display_name = ?, avatar_url = ?,
                profile = ?, preferences = ?, roles = ?,
                is_active = ?, is_verified = ?, last_login_at = ?,
                updated_at = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(&user.email)
        .bind(&user.username)
        .bind(&user.display_name)
        .bind(&user.avatar_url)
        .bind(&profile_json)
        .bind(&preferences_json)
        .bind(&roles_json)
        .bind(user.is_active)
        .bind(user.is_verified)
        .bind(user.last_login_at)
        .bind(user.updated_at)
        .bind(user.id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn delete(&self, id: &UserId) -> Result<()> {
        let now = chrono::Utc::now();
        query(
            r#"
            UPDATE users
            SET deleted_at = ?, updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(now)
        .bind(now)
        .bind(id.to_string())
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

#[derive(FromRow)]
struct UserRow {
    id: String,
    email: String,
    username: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
    profile: String,
    preferences: String,
    roles: String,
    is_active: bool,
    is_verified: bool,
    last_login_at: Option<chrono::DateTime<chrono::Utc>>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
    deleted_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: UserId::from(koreos_common::id::EntityId::parse(&row.id).unwrap()),
            email: row.email,
            username: row.username,
            display_name: row.display_name,
            avatar_url: row.avatar_url,
            profile: serde_json::from_str(&row.profile).unwrap_or_default(),
            preferences: serde_json::from_str(&row.preferences).unwrap_or_default(),
            roles: serde_json::from_str(&row.roles).unwrap_or_default(),
            is_active: row.is_active,
            is_verified: row.is_verified,
            last_login_at: row.last_login_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}