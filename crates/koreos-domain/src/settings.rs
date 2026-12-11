//! Settings Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// User settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UserSettings {
    pub user_id: EntityId,
    pub theme: Theme,
    pub language: Language,
    pub date_format: String,
    pub time_format: String,
    pub week_start: super::user::WeekStart,
    pub timezone: String,
    pub notifications: NotificationSettings,
    pub editor: EditorSettings,
    pub keyboard_shortcuts: bool,
    pub compact_mode: bool,
    pub auto_save: bool,
    pub sidebar_collapsed: bool,
    pub default_workspace_id: Option<WorkspaceId>,
    pub default_project_view: super::workspace::ProjectView,
    pub default_task_view: super::workspace::TaskView,
    pub custom: HashMap<String, serde_json::Value>,
    pub updated_at: DateTime<Utc>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            user_id: EntityId::new_v7(),
            theme: Theme::System,
            language: Language::English,
            date_format: "YYYY-MM-DD".to_string(),
            time_format: "HH:mm".to_string(),
            week_start: super::user::WeekStart::Monday,
            timezone: "UTC".to_string(),
            notifications: NotificationSettings::default(),
            editor: EditorSettings::default(),
            keyboard_shortcuts: true,
            compact_mode: false,
            auto_save: true,
            sidebar_collapsed: false,
            default_workspace_id: None,
            default_project_view: super::workspace::ProjectView::Kanban,
            default_task_view: super::workspace::TaskView::List,
            custom: HashMap::new(),
            updated_at: Utc::now(),
        }
    }
}

/// Theme
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}
impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Theme::System => write!(f, "system"),
            Theme::Light => write!(f, "light"),
            Theme::Dark => write!(f, "dark"),
        }
    }
}

/// Language
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    English,
    Spanish,
    French,
    German,
    Japanese,
    Chinese,
    Korean,
    Portuguese,
    Russian,
    Italian,
}
impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Language::English => write!(f, "english"),
            Language::Spanish => write!(f, "spanish"),
            Language::French => write!(f, "french"),
            Language::German => write!(f, "german"),
            Language::Japanese => write!(f, "japanese"),
            Language::Chinese => write!(f, "chinese"),
            Language::Korean => write!(f, "korean"),
            Language::Portuguese => write!(f, "portuguese"),
            Language::Russian => write!(f, "russian"),
            Language::Italian => write!(f, "italian"),
        }
    }
}

/// Notification settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct NotificationSettings {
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
    pub sound_enabled: bool,
    pub desktop_enabled: bool,
}

/// Editor settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct EditorSettings {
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
    pub vim_mode: bool,
}

/// Workspace settings (domain level)
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct WorkspaceSettings {
    pub workspace_id: WorkspaceId,
    pub default_project_view: super::workspace::ProjectView,
    pub default_task_view: super::workspace::TaskView,
    pub enable_task_dependencies: bool,
    pub enable_task_recurrence: bool,
    pub enable_time_tracking: bool,
    pub default_task_priority: super::task::TaskPriority,
    pub working_hours: super::workspace::WorkingHours,
    pub notifications: super::workspace::WorkspaceNotificationSettings,
    pub theme: Option<Theme>,
    pub language: Option<Language>,
    pub custom_task_fields: Vec<super::workspace::CustomField>,
    pub custom_project_fields: Vec<super::workspace::CustomField>,
    pub retention_days: u32,
    pub max_file_size: u64,
    pub allowed_extensions: Vec<String>,
    pub enable_agents: bool,
    pub enable_workflows: bool,
    pub enable_integrations: bool,
    pub custom: HashMap<String, serde_json::Value>,
    pub updated_at: DateTime<Utc>,
}