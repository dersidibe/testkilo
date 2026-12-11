//! User Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, UserId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// User entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct User {
    pub id: UserId,
    pub email: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub profile: UserProfile,
    pub preferences: UserPreferences,
    pub roles: Vec<UserRole>,
    pub is_active: bool,
    pub is_verified: bool,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl User {
    pub fn new(email: String, username: String) -> Self {
        let now = Utc::now();
        Self {
            id: UserId::new(),
            email,
            username,
            display_name: None,
            avatar_url: None,
            profile: UserProfile::default(),
            preferences: UserPreferences::default(),
            roles: vec![UserRole::User],
            is_active: true,
            is_verified: false,
            last_login_at: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    pub fn has_role(&self, role: UserRole) -> bool {
        self.roles.contains(&role)
    }
}

/// User profile
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UserProfile {
    #[validate(length(max = 500))]
    pub bio: Option<String>,
    pub location: Option<String>,
    pub website: Option<String>,
    pub company: Option<String>,
    pub job_title: Option<String>,
    pub timezone: String,
    pub locale: String,
    pub social_links: HashMap<String, String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            bio: None,
            location: None,
            website: None,
            company: None,
            job_title: None,
            timezone: "UTC".to_string(),
            locale: "en".to_string(),
            social_links: HashMap::new(),
            custom_fields: HashMap::new(),
        }
    }
}

/// User preferences
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UserPreferences {
    pub theme: crate::settings::Theme,
    pub language: crate::settings::Language,
    pub date_format: String,
    pub time_format: String,
    pub week_start: WeekStart,
    pub notifications: NotificationPreferences,
    pub editor: EditorPreferences,
    pub keyboard_shortcuts: bool,
    pub compact_mode: bool,
    pub auto_save: bool,
    pub custom: HashMap<String, serde_json::Value>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            theme: crate::settings::Theme::System,
            language: crate::settings::Language::English,
            date_format: "YYYY-MM-DD".to_string(),
            time_format: "HH:mm".to_string(),
            week_start: WeekStart::Monday,
            notifications: NotificationPreferences::default(),
            editor: EditorPreferences::default(),
            keyboard_shortcuts: true,
            compact_mode: false,
            auto_save: true,
            custom: HashMap::new(),
        }
    }
}

/// Week start day
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WeekStart {
    #[default]
    Monday,
    Sunday,
    Saturday,
}
impl std::fmt::Display for WeekStart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WeekStart::Monday => write!(f, "monday"),
            WeekStart::Sunday => write!(f, "sunday"),
            WeekStart::Saturday => write!(f, "saturday"),
        }
    }
}

/// Notification preferences
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct NotificationPreferences {
    pub email_enabled: bool,
    pub push_enabled: bool,
    pub in_app_enabled: bool,
    pub task_assigned: bool,
    pub task_updated: bool,
    pub task_commented: bool,
    pub mentioned: bool,
    pub project_updated: bool,
    pub workflow_events: bool,
    pub agent_events: bool,
    pub daily_digest: bool,
    pub weekly_digest: bool,
    pub marketing_emails: bool,
}

/// Editor preferences
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct EditorPreferences {
    pub font_size: u8,
    pub font_family: String,
    pub line_height: f32,
    pub tab_size: u8,
    pub word_wrap: bool,
    pub minimap: bool,
    pub line_numbers: bool,
    pub auto_indent: bool,
    pub format_on_save: bool,
    pub lint_on_save: bool,
}

/// User role
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SuperAdmin,
    Admin,
    User,
    Viewer,
    Guest,
}