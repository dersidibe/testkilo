//! Settings Repository

use async_trait::async_trait;
use koreos_common::error::Result;
use koreos_common::id::{EntityId, WorkspaceId};
use koreos_domain::settings::{UserSettings, WorkspaceSettings, Theme, Language, NotificationSettings, EditorSettings};
use koreos_infrastructure::database::DatabasePool;
use sqlx::{query, query_as, FromRow, SqlitePool};
use std::collections::HashMap;
use std::sync::Arc;

use crate::BaseRepository;

#[async_trait]
pub trait SettingsRepositoryTrait: Send + Sync {
    async fn get_user_settings(&self, user_id: &EntityId) -> Result<Option<UserSettings>>;
    async fn set_user_settings(&self, settings: &UserSettings) -> Result<()>;

    async fn get_workspace_settings(&self, workspace_id: &WorkspaceId) -> Result<Option<WorkspaceSettings>>;
    async fn set_workspace_settings(&self, settings: &WorkspaceSettings) -> Result<()>;
}

pub struct SettingsRepository {
    base: BaseRepository,
}

impl SettingsRepository {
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
impl SettingsRepositoryTrait for SettingsRepository {
    async fn get_user_settings(&self, user_id: &EntityId) -> Result<Option<UserSettings>> {
        let row = query_as::<_, UserSettingsRow>(
            r#"
            SELECT user_id, theme, language, date_format, time_format,
                   week_start, timezone, notifications, editor,
                   keyboard_shortcuts, compact_mode, auto_save,
                   sidebar_collapsed, default_workspace_id,
                   default_project_view, default_task_view, custom,
                   updated_at
            FROM user_settings
            WHERE user_id = ?
            "#,
        )
        .bind(user_id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn set_user_settings(&self, settings: &UserSettings) -> Result<()> {
        let notifications_json = serde_json::to_string(&settings.notifications)?;
        let editor_json = serde_json::to_string(&settings.editor)?;
        let custom_json = serde_json::to_string(&settings.custom)?;

        let theme_str = settings.theme.to_string();
        let language_str = settings.language.to_string();
        let week_start_str = settings.week_start.to_string();
        let default_ws_id = settings.default_workspace_id.map(|id| id.to_string());
        let default_project_view_str = settings.default_project_view.to_string();
        let default_task_view_str = settings.default_task_view.to_string();

        query(
            r#"
            INSERT INTO user_settings (
                user_id, theme, language, date_format, time_format,
                week_start, timezone, notifications, editor,
                keyboard_shortcuts, compact_mode, auto_save,
                sidebar_collapsed, default_workspace_id,
                default_project_view, default_task_view, custom,
                updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(user_id) DO UPDATE SET
                theme = ?, language = ?, date_format = ?, time_format = ?,
                week_start = ?, timezone = ?, notifications = ?, editor = ?,
                keyboard_shortcuts = ?, compact_mode = ?, auto_save = ?,
                sidebar_collapsed = ?, default_workspace_id = ?,
                default_project_view = ?, default_task_view = ?, custom = ?,
                updated_at = ?
            "#,
        )
        .bind(settings.user_id.to_string())
        .bind(&theme_str)
        .bind(&language_str)
        .bind(&settings.date_format)
        .bind(&settings.time_format)
        .bind(&week_start_str)
        .bind(&settings.timezone)
        .bind(&notifications_json)
        .bind(&editor_json)
        .bind(settings.keyboard_shortcuts)
        .bind(settings.compact_mode)
        .bind(settings.auto_save)
        .bind(settings.sidebar_collapsed)
        .bind(&default_ws_id)
        .bind(&default_project_view_str)
        .bind(&default_task_view_str)
        .bind(&custom_json)
        .bind(settings.updated_at)
        // ON CONFLICT
        .bind(&theme_str)
        .bind(&language_str)
        .bind(&settings.date_format)
        .bind(&settings.time_format)
        .bind(&week_start_str)
        .bind(&settings.timezone)
        .bind(&notifications_json)
        .bind(&editor_json)
        .bind(settings.keyboard_shortcuts)
        .bind(settings.compact_mode)
        .bind(settings.auto_save)
        .bind(settings.sidebar_collapsed)
        .bind(&default_ws_id)
        .bind(&default_project_view_str)
        .bind(&default_task_view_str)
        .bind(&custom_json)
        .bind(settings.updated_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }

    async fn get_workspace_settings(&self, workspace_id: &WorkspaceId) -> Result<Option<WorkspaceSettings>> {
        let row = query_as::<_, WorkspaceSettingsRow>(
            r#"
            SELECT workspace_id, default_project_view, default_task_view,
                   enable_task_dependencies, enable_task_recurrence, enable_time_tracking,
                   default_task_priority, working_hours, notifications,
                   theme, language, custom_task_fields, custom_project_fields,
                   retention_days, max_file_size, allowed_extensions,
                   enable_agents, enable_workflows, enable_integrations,
                   custom, updated_at
            FROM workspace_settings
            WHERE workspace_id = ?
            "#,
        )
        .bind(workspace_id.to_string())
        .fetch_optional(self.pool())
        .await?;

        Ok(row.map(Into::into))
    }

    async fn set_workspace_settings(&self, settings: &WorkspaceSettings) -> Result<()> {
        let working_hours_json = serde_json::to_string(&settings.working_hours)?;
        let notifications_json = serde_json::to_string(&settings.notifications)?;
        let custom_task_fields_json = serde_json::to_string(&settings.custom_task_fields)?;
        let custom_project_fields_json = serde_json::to_string(&settings.custom_project_fields)?;
        let allowed_extensions_json = serde_json::to_string(&settings.allowed_extensions)?;
        let custom_json = serde_json::to_string(&settings.custom)?;

        let default_project_view_str = settings.default_project_view.to_string();
        let default_task_view_str = settings.default_task_view.to_string();
        let default_task_priority_str = settings.default_task_priority.to_string();
        let theme_str = settings.theme.map(|t| t.to_string());
        let language_str = settings.language.map(|l| l.to_string());

        query(
            r#"
            INSERT INTO workspace_settings (
                workspace_id, default_project_view, default_task_view,
                enable_task_dependencies, enable_task_recurrence, enable_time_tracking,
                default_task_priority, working_hours, notifications,
                theme, language, custom_task_fields, custom_project_fields,
                retention_days, max_file_size, allowed_extensions,
                enable_agents, enable_workflows, enable_integrations,
                custom, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(workspace_id) DO UPDATE SET
                default_project_view = ?, default_task_view = ?,
                enable_task_dependencies = ?, enable_task_recurrence = ?, enable_time_tracking = ?,
                default_task_priority = ?, working_hours = ?, notifications = ?,
                theme = ?, language = ?, custom_task_fields = ?, custom_project_fields = ?,
                retention_days = ?, max_file_size = ?, allowed_extensions = ?,
                enable_agents = ?, enable_workflows = ?, enable_integrations = ?,
                custom = ?, updated_at = ?
            "#,
        )
        .bind(settings.workspace_id.to_string())
        .bind(&default_project_view_str)
        .bind(&default_task_view_str)
        .bind(settings.enable_task_dependencies)
        .bind(settings.enable_task_recurrence)
        .bind(settings.enable_time_tracking)
        .bind(&default_task_priority_str)
        .bind(&working_hours_json)
        .bind(&notifications_json)
        .bind(&theme_str)
        .bind(&language_str)
        .bind(&custom_task_fields_json)
        .bind(&custom_project_fields_json)
        .bind(settings.retention_days)
        .bind(settings.max_file_size as i64)
        .bind(&allowed_extensions_json)
        .bind(settings.enable_agents)
        .bind(settings.enable_workflows)
        .bind(settings.enable_integrations)
        .bind(&custom_json)
        .bind(settings.updated_at)
        // ON CONFLICT
        .bind(&default_project_view_str)
        .bind(&default_task_view_str)
        .bind(settings.enable_task_dependencies)
        .bind(settings.enable_task_recurrence)
        .bind(settings.enable_time_tracking)
        .bind(&default_task_priority_str)
        .bind(&working_hours_json)
        .bind(&notifications_json)
        .bind(&theme_str)
        .bind(&language_str)
        .bind(&custom_task_fields_json)
        .bind(&custom_project_fields_json)
        .bind(settings.retention_days)
        .bind(settings.max_file_size as i64)
        .bind(&allowed_extensions_json)
        .bind(settings.enable_agents)
        .bind(settings.enable_workflows)
        .bind(settings.enable_integrations)
        .bind(&custom_json)
        .bind(settings.updated_at)
        .execute(self.pool())
        .await?;

        Ok(())
    }
}

#[derive(FromRow)]
struct UserSettingsRow {
    user_id: String,
    theme: String,
    language: String,
    date_format: String,
    time_format: String,
    week_start: String,
    timezone: String,
    notifications: String,
    editor: String,
    keyboard_shortcuts: bool,
    compact_mode: bool,
    auto_save: bool,
    sidebar_collapsed: bool,
    default_workspace_id: Option<String>,
    default_project_view: String,
    default_task_view: String,
    custom: String,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<UserSettingsRow> for UserSettings {
    fn from(row: UserSettingsRow) -> Self {
        Self {
            user_id: koreos_common::id::EntityId::parse(&row.user_id).unwrap(),
            theme: match row.theme.as_str() {
                "light" => Theme::Light,
                "dark" => Theme::Dark,
                "system" => Theme::System,
                _ => Theme::System,
            },
            language: match row.language.as_str() {
                "english" => Language::English,
                "spanish" => Language::Spanish,
                "french" => Language::French,
                "german" => Language::German,
                "japanese" => Language::Japanese,
                "chinese" => Language::Chinese,
                "korean" => Language::Korean,
                "portuguese" => Language::Portuguese,
                "russian" => Language::Russian,
                "italian" => Language::Italian,
                _ => Language::English,
            },
            date_format: row.date_format,
            time_format: row.time_format,
            week_start: match row.week_start.as_str() {
                "sunday" => koreos_domain::user::WeekStart::Sunday,
                "monday" => koreos_domain::user::WeekStart::Monday,
                "saturday" => koreos_domain::user::WeekStart::Saturday,
                _ => koreos_domain::user::WeekStart::Monday,
            },
            timezone: row.timezone,
            notifications: serde_json::from_str(&row.notifications).unwrap_or_default(),
            editor: serde_json::from_str(&row.editor).unwrap_or_default(),
            keyboard_shortcuts: row.keyboard_shortcuts,
            compact_mode: row.compact_mode,
            auto_save: row.auto_save,
            sidebar_collapsed: row.sidebar_collapsed,
            default_workspace_id: row.default_workspace_id.map(|s| koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&s).unwrap())),
            default_project_view: match row.default_project_view.as_str() {
                "kanban" => koreos_domain::workspace::ProjectView::Kanban,
                "list" => koreos_domain::workspace::ProjectView::List,
                "calendar" => koreos_domain::workspace::ProjectView::Calendar,
                "timeline" => koreos_domain::workspace::ProjectView::Timeline,
                "gantt" => koreos_domain::workspace::ProjectView::Gantt,
                _ => koreos_domain::workspace::ProjectView::Kanban,
            },
            default_task_view: match row.default_task_view.as_str() {
                "list" => koreos_domain::workspace::TaskView::List,
                "kanban" => koreos_domain::workspace::TaskView::Kanban,
                "calendar" => koreos_domain::workspace::TaskView::Calendar,
                "table" => koreos_domain::workspace::TaskView::Table,
                _ => koreos_domain::workspace::TaskView::List,
            },
            custom: serde_json::from_str(&row.custom).unwrap_or_default(),
            updated_at: row.updated_at,
        }
    }
}

#[derive(FromRow)]
struct WorkspaceSettingsRow {
    workspace_id: String,
    default_project_view: String,
    default_task_view: String,
    enable_task_dependencies: bool,
    enable_task_recurrence: bool,
    enable_time_tracking: bool,
    default_task_priority: String,
    working_hours: String,
    notifications: String,
    theme: Option<String>,
    language: Option<String>,
    custom_task_fields: String,
    custom_project_fields: String,
    retention_days: u32,
    max_file_size: u64,
    allowed_extensions: String,
    enable_agents: bool,
    enable_workflows: bool,
    enable_integrations: bool,
    custom: String,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<WorkspaceSettingsRow> for WorkspaceSettings {
    fn from(row: WorkspaceSettingsRow) -> Self {
        Self {
            workspace_id: koreos_common::id::WorkspaceId::from(koreos_common::id::EntityId::parse(&row.workspace_id).unwrap()),
            default_project_view: match row.default_project_view.as_str() {
                "kanban" => koreos_domain::workspace::ProjectView::Kanban,
                "list" => koreos_domain::workspace::ProjectView::List,
                "calendar" => koreos_domain::workspace::ProjectView::Calendar,
                "timeline" => koreos_domain::workspace::ProjectView::Timeline,
                "gantt" => koreos_domain::workspace::ProjectView::Gantt,
                _ => koreos_domain::workspace::ProjectView::Kanban,
            },
            default_task_view: match row.default_task_view.as_str() {
                "list" => koreos_domain::workspace::TaskView::List,
                "kanban" => koreos_domain::workspace::TaskView::Kanban,
                "calendar" => koreos_domain::workspace::TaskView::Calendar,
                "table" => koreos_domain::workspace::TaskView::Table,
                _ => koreos_domain::workspace::TaskView::List,
            },
            enable_task_dependencies: row.enable_task_dependencies,
            enable_task_recurrence: row.enable_task_recurrence,
            enable_time_tracking: row.enable_time_tracking,
            default_task_priority: match row.default_task_priority.as_str() {
                "none" => koreos_domain::task::TaskPriority::None,
                "low" => koreos_domain::task::TaskPriority::Low,
                "medium" => koreos_domain::task::TaskPriority::Medium,
                "high" => koreos_domain::task::TaskPriority::High,
                "critical" => koreos_domain::task::TaskPriority::Critical,
                _ => koreos_domain::task::TaskPriority::Medium,
            },
            working_hours: serde_json::from_str(&row.working_hours).unwrap_or_default(),
            notifications: serde_json::from_str(&row.notifications).unwrap_or_default(),
            theme: row.theme.map(|t| match t.as_str() {
                "light" => Theme::Light,
                "dark" => Theme::Dark,
                "system" => Theme::System,
                _ => Theme::System,
            }),
            language: row.language.map(|l| match l.as_str() {
                "english" => Language::English,
                "spanish" => Language::Spanish,
                "french" => Language::French,
                "german" => Language::German,
                "japanese" => Language::Japanese,
                "chinese" => Language::Chinese,
                "korean" => Language::Korean,
                "portuguese" => Language::Portuguese,
                "russian" => Language::Russian,
                "italian" => Language::Italian,
                _ => Language::English,
            }),
            custom_task_fields: serde_json::from_str(&row.custom_task_fields).unwrap_or_default(),
            custom_project_fields: serde_json::from_str(&row.custom_project_fields).unwrap_or_default(),
            retention_days: row.retention_days,
            max_file_size: row.max_file_size,
            allowed_extensions: serde_json::from_str(&row.allowed_extensions).unwrap_or_default(),
            enable_agents: row.enable_agents,
            enable_workflows: row.enable_workflows,
            enable_integrations: row.enable_integrations,
            custom: serde_json::from_str(&row.custom).unwrap_or_default(),
            updated_at: row.updated_at,
        }
    }
}