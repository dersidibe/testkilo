//! Project Domain Entity
//!
//! A project is a container for tasks, milestones, documents, and knowledge
//! within a workspace.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, ProjectId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::user::UserRole;

use regex::Regex;
use std::sync::OnceLock;

/// Color hex regex pattern (#RRGGBB)
static COLOR_HEX_PATTERN: OnceLock<Regex> = OnceLock::new();

/// Initialize the color hex regex (must be called before validation)
fn init_color_hex_regex() -> &'static Regex {
    COLOR_HEX_PATTERN.get_or_init(|| Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap())
}

/// Project entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Project {
    /// Unique identifier
    pub id: ProjectId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Project name
    #[validate(length(min = 1, max = 200))]
    pub name: String,

    /// Project description
    #[validate(length(max = 5000))]
    pub description: Option<String>,

    /// Project status
    pub status: ProjectStatus,

    /// Project priority
    pub priority: ProjectPriority,

    /// Project owner
    pub owner_id: EntityId,

    /// Start date
    pub start_date: Option<DateTime<Utc>>,

    /// Due date
    pub due_date: Option<DateTime<Utc>>,

    /// Completion date
    pub completed_at: Option<DateTime<Utc>>,

    /// Tags
    pub tags: Vec<String>,

    /// Custom fields
    pub custom_fields: HashMap<String, serde_json::Value>,

    /// Project metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Project color (hex)
    #[validate(regex(path = "COLOR_HEX_PATTERN"))]
    pub color: Option<String>,

    /// Project icon
    pub icon: Option<String>,

    /// Is archived
    pub is_archived: bool,

    /// Position for ordering
    pub position: i32,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: u64,
}

impl Project {
    /// Create a new project
    pub fn new(
        workspace_id: WorkspaceId,
        name: String,
        description: Option<String>,
        owner_id: EntityId,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: ProjectId::new(),
            workspace_id,
            name,
            description,
            status: ProjectStatus::Planning,
            priority: ProjectPriority::Medium,
            owner_id,
            start_date: None,
            due_date: None,
            completed_at: None,
            tags: Vec::new(),
            custom_fields: HashMap::new(),
            metadata: HashMap::new(),
            color: None,
            icon: None,
            is_archived: false,
            position: 0,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }

    /// Check if project is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if project is active
    pub fn is_active(&self) -> bool {
        !self.is_deleted() && !self.is_archived && matches!(self.status, ProjectStatus::Active)
    }

    /// Check if project is completed
    pub fn is_completed(&self) -> bool {
        matches!(self.status, ProjectStatus::Completed)
    }

    /// Check if user is owner
    pub fn is_owner(&self, user_id: &EntityId) -> bool {
        self.owner_id == *user_id
    }

    /// Update project status
    pub fn set_status(&mut self, status: ProjectStatus) {
        let was_completed = self.is_completed();
        self.status = status;
        self.updated_at = Utc::now();
        self.version += 1;

        // Set completion date if newly completed
        if !was_completed && self.is_completed() {
            self.completed_at = Some(Utc::now());
        }
    }

    /// Archive the project
    pub fn archive(&mut self) {
        self.is_archived = true;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Restore archived project
    pub fn restore(&mut self) {
        self.is_archived = false;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Soft delete the project
    pub fn delete(&mut self) {
        self.deleted_at = Some(Utc::now());
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update basic info
    pub fn update_info(&mut self, name: Option<String>, description: Option<String>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(description) = description {
            self.description = Some(description);
        }
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update dates
    pub fn update_dates(&mut self, start_date: Option<DateTime<Utc>>, due_date: Option<DateTime<Utc>>) {
        self.start_date = start_date;
        self.due_date = due_date;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Add a tag
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.updated_at = Utc::now();
            self.version += 1;
        }
    }

    /// Remove a tag
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Check if project is overdue
    pub fn is_overdue(&self) -> bool {
        if let Some(due_date) = self.due_date {
            !self.is_completed() && due_date < Utc::now()
        } else {
            false
        }
    }

    /// Get progress percentage (0-100)
    pub fn progress(&self, total_tasks: u32, completed_tasks: u32) -> u8 {
        if total_tasks == 0 {
            0
        } else {
            ((completed_tasks as f64 / total_tasks as f64) * 100.0).round() as u8
        }
    }
}

/// Project status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Planning,
    Active,
    OnHold,
    Completed,
    Archived,
}

impl Default for ProjectStatus {
    fn default() -> Self {
        ProjectStatus::Planning
    }
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectStatus::Planning => write!(f, "planning"),
            ProjectStatus::Active => write!(f, "active"),
            ProjectStatus::OnHold => write!(f, "on_hold"),
            ProjectStatus::Completed => write!(f, "completed"),
            ProjectStatus::Archived => write!(f, "archived"),
        }
    }
}

impl ProjectStatus {
    /// Get all valid status transitions from this status
    pub fn valid_transitions(&self) -> Vec<ProjectStatus> {
        match self {
            ProjectStatus::Planning => vec![ProjectStatus::Active, ProjectStatus::OnHold, ProjectStatus::Archived],
            ProjectStatus::Active => vec![ProjectStatus::OnHold, ProjectStatus::Completed, ProjectStatus::Archived],
            ProjectStatus::OnHold => vec![ProjectStatus::Active, ProjectStatus::Planning, ProjectStatus::Archived],
            ProjectStatus::Completed => vec![ProjectStatus::Active, ProjectStatus::Archived],
            ProjectStatus::Archived => vec![ProjectStatus::Planning],
        }
    }

    /// Check if transition to target status is valid
    pub fn can_transition_to(&self, target: ProjectStatus) -> bool {
        self.valid_transitions().contains(&target)
    }
}

/// Project priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectPriority {
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

impl Default for ProjectPriority {
    fn default() -> Self {
        ProjectPriority::Medium
    }
}

impl std::fmt::Display for ProjectPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectPriority::None => write!(f, "none"),
            ProjectPriority::Low => write!(f, "low"),
            ProjectPriority::Medium => write!(f, "medium"),
            ProjectPriority::High => write!(f, "high"),
            ProjectPriority::Critical => write!(f, "critical"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_creation() {
        let project = Project::new(
            crate::workspace::WorkspaceId::new(),
            "My Project".to_string(),
            Some("Description".to_string()),
            EntityId::new_v7(),
        );
        assert_eq!(project.status, ProjectStatus::Planning);
        assert_eq!(project.priority, ProjectPriority::Medium);
        assert!(!project.is_deleted());
        assert!(!project.is_active());
    }

    #[test]
    fn test_project_status_transitions() {
        assert!(ProjectStatus::Planning.can_transition_to(ProjectStatus::Active));
        assert!(ProjectStatus::Active.can_transition_to(ProjectStatus::Completed));
        assert!(!ProjectStatus::Completed.can_transition_to(ProjectStatus::Planning));
        assert!(ProjectStatus::Archived.can_transition_to(ProjectStatus::Planning));
    }

    #[test]
    fn test_project_archive() {
        let mut project = Project::new(
            crate::workspace::WorkspaceId::new(),
            "Test".to_string(),
            None,
            EntityId::new_v7(),
        );
        project.archive();
        assert!(project.is_archived);
        project.restore();
        assert!(!project.is_archived);
    }

    #[test]
    fn test_project_tags() {
        let mut project = Project::new(
            crate::workspace::WorkspaceId::new(),
            "Test".to_string(),
            None,
            EntityId::new_v7(),
        );
        project.add_tag("frontend".to_string());
        project.add_tag("backend".to_string());
        assert_eq!(project.tags.len(), 2);
        project.remove_tag("frontend");
        assert_eq!(project.tags.len(), 1);
        assert_eq!(project.tags[0], "backend");
    }

    #[test]
    fn test_project_overdue() {
        let mut project = Project::new(
            crate::workspace::WorkspaceId::new(),
            "Test".to_string(),
            None,
            EntityId::new_v7(),
        );
        project.due_date = Some(Utc::now() - chrono::Duration::days(1));
        assert!(project.is_overdue());

        project.set_status(ProjectStatus::Completed);
        assert!(!project.is_overdue());
    }
}