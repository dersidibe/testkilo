//! Task Domain Entity
//!
//! Tasks are the core work items in KoreOS. They support hierarchy,
//! dependencies, checklists, comments, labels, and attachments.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, ProjectId, TaskId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

use regex::Regex;
use std::sync::OnceLock;

/// Color hex regex pattern (#RRGGBB)
static COLOR_HEX_PATTERN: OnceLock<Regex> = OnceLock::new();

/// Initialize the color hex regex (must be called before validation)
fn init_color_hex_regex() -> &'static Regex {
    COLOR_HEX_PATTERN.get_or_init(|| Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap())
}

/// Task entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Task {
    /// Unique identifier
    pub id: TaskId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Project ID (optional for standalone tasks)
    pub project_id: Option<ProjectId>,

    /// Parent task ID (for hierarchy)
    pub parent_task_id: Option<TaskId>,

    /// Task title
    #[validate(length(min = 1, max = 500))]
    pub title: String,

    /// Task description (markdown)
    #[validate(length(max = 50000))]
    pub description: Option<String>,

    /// Task status
    pub status: TaskStatus,

    /// Task priority
    pub priority: TaskPriority,

    /// Assignee user ID
    pub assignee_id: Option<EntityId>,

    /// Reporter user ID
    pub reporter_id: EntityId,

    /// Due date
    pub due_date: Option<DateTime<Utc>>,

    /// Start date
    pub start_date: Option<DateTime<Utc>>,

    /// Completion date
    pub completed_at: Option<DateTime<Utc>>,

    /// Estimated effort (in minutes)
    pub estimated_effort: Option<u32>,

    /// Actual effort (in minutes)
    pub actual_effort: Option<u32>,

    /// Time spent (in minutes)
    pub time_spent: u32,

    /// Tags
    pub tags: Vec<String>,

    /// Labels
    pub labels: Vec<TaskLabel>,

    /// Position for ordering (within column/sprint)
    pub position: f64,

    /// Task dependencies
    pub dependencies: Vec<TaskDependency>,

    /// Checklists
    pub checklists: Vec<TaskChecklist>,

    /// Custom fields
    pub custom_fields: HashMap<String, serde_json::Value>,

    /// Task metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Is recurring
    pub is_recurring: bool,

    /// Recurrence rule (RRule format)
    pub recurrence_rule: Option<String>,

    /// Parent recurring task ID
    pub recurring_parent_id: Option<TaskId>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: u64,
}

impl Task {
    /// Create a new task
    pub fn new(
        workspace_id: WorkspaceId,
        project_id: Option<ProjectId>,
        title: String,
        reporter_id: EntityId,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: TaskId::new(),
            workspace_id,
            project_id,
            parent_task_id: None,
            title,
            description: None,
            status: TaskStatus::Inbox,
            priority: TaskPriority::Medium,
            assignee_id: None,
            reporter_id,
            due_date: None,
            start_date: None,
            completed_at: None,
            estimated_effort: None,
            actual_effort: None,
            time_spent: 0,
            tags: Vec::new(),
            labels: Vec::new(),
            position: 0.0,
            dependencies: Vec::new(),
            checklists: Vec::new(),
            custom_fields: HashMap::new(),
            metadata: HashMap::new(),
            is_recurring: false,
            recurrence_rule: None,
            recurring_parent_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }

    /// Create a subtask
    pub fn new_subtask(
        workspace_id: WorkspaceId,
        project_id: Option<ProjectId>,
        parent_task_id: TaskId,
        title: String,
        reporter_id: EntityId,
    ) -> Self {
        let mut task = Self::new(workspace_id, project_id, title, reporter_id);
        task.parent_task_id = Some(parent_task_id);
        task
    }

    /// Check if task is deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Check if task is completed
    pub fn is_completed(&self) -> bool {
        matches!(self.status, TaskStatus::Done)
    }

    /// Check if task is in progress
    pub fn is_in_progress(&self) -> bool {
        matches!(self.status, TaskStatus::InProgress)
    }

    /// Check if task is blocked
    pub fn is_blocked(&self) -> bool {
        matches!(self.status, TaskStatus::Blocked)
    }

    /// Check if task is overdue
    pub fn is_overdue(&self) -> bool {
        if let Some(due_date) = self.due_date {
            !self.is_completed() && due_date < Utc::now()
        } else {
            false
        }
    }

    /// Check if user is assignee
    pub fn is_assignee(&self, user_id: &EntityId) -> bool {
        self.assignee_id.as_ref() == Some(user_id)
    }

    /// Check if user is reporter
    pub fn is_reporter(&self, user_id: &EntityId) -> bool {
        self.reporter_id == *user_id
    }

    /// Update task status
    pub fn set_status(&mut self, status: TaskStatus) {
        let was_completed = self.is_completed();
        self.status = status;
        self.updated_at = Utc::now();
        self.version += 1;

        // Set completion date if newly completed
        if !was_completed && self.is_completed() {
            self.completed_at = Some(Utc::now());
        } else if was_completed && !self.is_completed() {
            self.completed_at = None;
        }
    }

    /// Assign task to user
    pub fn assign(&mut self, user_id: EntityId) {
        self.assignee_id = Some(user_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Unassign task
    pub fn unassign(&mut self) {
        self.assignee_id = None;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update priority
    pub fn set_priority(&mut self, priority: TaskPriority) {
        self.priority = priority;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update dates
    pub fn set_dates(&mut self, start_date: Option<DateTime<Utc>>, due_date: Option<DateTime<Utc>>) {
        self.start_date = start_date;
        self.due_date = due_date;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update effort estimates
    pub fn set_effort(&mut self, estimated: Option<u32>, actual: Option<u32>) {
        self.estimated_effort = estimated;
        self.actual_effort = actual;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Add time spent
    pub fn add_time_spent(&mut self, minutes: u32) {
        self.time_spent += minutes;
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

    /// Add a label
    pub fn add_label(&mut self, label: TaskLabel) {
        if !self.labels.iter().any(|l| l.id == label.id) {
            self.labels.push(label);
            self.updated_at = Utc::now();
            self.version += 1;
        }
    }

    /// Remove a label
    pub fn remove_label(&mut self, label_id: &EntityId) {
        self.labels.retain(|l| &l.id != label_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Add a dependency
    pub fn add_dependency(&mut self, dependency: TaskDependency) {
        if !self.dependencies.iter().any(|d| d.depends_on_task_id == dependency.depends_on_task_id) {
            self.dependencies.push(dependency);
            self.updated_at = Utc::now();
            self.version += 1;
        }
    }

    /// Remove a dependency
    pub fn remove_dependency(&mut self, depends_on_task_id: &TaskId) {
        self.dependencies.retain(|d| &d.depends_on_task_id != depends_on_task_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Add a checklist
    pub fn add_checklist(&mut self, checklist: TaskChecklist) {
        self.checklists.push(checklist);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Remove a checklist
    pub fn remove_checklist(&mut self, checklist_id: &EntityId) {
        self.checklists.retain(|c| &c.id != checklist_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Get completion percentage from checklists
    pub fn checklist_progress(&self) -> u8 {
        if self.checklists.is_empty() {
            return 100;
        }

        let total_items: usize = self.checklists.iter().map(|c| c.items.len()).sum();
        if total_items == 0 {
            return 100;
        }

        let completed_items: usize = self.checklists.iter()
            .flat_map(|c| &c.items)
            .filter(|i| i.is_completed)
            .count();

        ((completed_items as f64 / total_items as f64) * 100.0).round() as u8
    }

    /// Soft delete the task
    pub fn delete(&mut self) {
        self.deleted_at = Some(Utc::now());
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Get all subtask IDs (recursive)
    pub fn get_subtask_ids(&self, all_tasks: &[Task]) -> Vec<TaskId> {
        let mut ids = Vec::new();
        for task in all_tasks {
            if task.parent_task_id == Some(self.id) {
                ids.push(task.id);
                ids.extend(task.get_subtask_ids(all_tasks));
            }
        }
        ids
    }
}

/// Task status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Inbox,
    Todo,
    InProgress,
    Blocked,
    InReview,
    Done,
    Cancelled,
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus::Inbox
    }
}

impl std::fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskStatus::Inbox => write!(f, "inbox"),
            TaskStatus::Todo => write!(f, "todo"),
            TaskStatus::InProgress => write!(f, "in_progress"),
            TaskStatus::Blocked => write!(f, "blocked"),
            TaskStatus::InReview => write!(f, "in_review"),
            TaskStatus::Done => write!(f, "done"),
            TaskStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl TaskStatus {
    /// Get all valid status transitions from this status
    pub fn valid_transitions(&self) -> Vec<TaskStatus> {
        match self {
            TaskStatus::Inbox => vec![TaskStatus::Todo, TaskStatus::InProgress, TaskStatus::Cancelled],
            TaskStatus::Todo => vec![TaskStatus::InProgress, TaskStatus::Inbox, TaskStatus::Cancelled],
            TaskStatus::InProgress => vec![TaskStatus::InReview, TaskStatus::Done, TaskStatus::Blocked, TaskStatus::Todo, TaskStatus::Cancelled],
            TaskStatus::Blocked => vec![TaskStatus::InProgress, TaskStatus::Todo, TaskStatus::Cancelled],
            TaskStatus::InReview => vec![TaskStatus::Done, TaskStatus::InProgress, TaskStatus::Blocked, TaskStatus::Cancelled],
            TaskStatus::Done => vec![TaskStatus::InProgress, TaskStatus::InReview, TaskStatus::Cancelled],
            TaskStatus::Cancelled => vec![TaskStatus::Inbox, TaskStatus::Todo],
        }
    }

    /// Check if transition to target status is valid
    pub fn can_transition_to(&self, target: TaskStatus) -> bool {
        self.valid_transitions().contains(&target)
    }

    /// Get status category for UI grouping
    pub fn category(&self) -> TaskStatusCategory {
        match self {
            TaskStatus::Inbox => TaskStatusCategory::Backlog,
            TaskStatus::Todo => TaskStatusCategory::Backlog,
            TaskStatus::InProgress => TaskStatusCategory::InProgress,
            TaskStatus::Blocked => TaskStatusCategory::InProgress,
            TaskStatus::InReview => TaskStatusCategory::InProgress,
            TaskStatus::Done => TaskStatusCategory::Completed,
            TaskStatus::Cancelled => TaskStatusCategory::Cancelled,
        }
    }
}

/// Task status category for UI
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatusCategory {
    Backlog,
    InProgress,
    Completed,
    Cancelled,
}

/// Task priority
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

impl Default for TaskPriority {
    fn default() -> Self {
        TaskPriority::Medium
    }
}

impl std::fmt::Display for TaskPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaskPriority::None => write!(f, "none"),
            TaskPriority::Low => write!(f, "low"),
            TaskPriority::Medium => write!(f, "medium"),
            TaskPriority::High => write!(f, "high"),
            TaskPriority::Critical => write!(f, "critical"),
        }
    }
}

/// Task dependency
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskDependency {
    /// Unique identifier
    pub id: EntityId,

    /// The task this dependency belongs to
    pub task_id: TaskId,

    /// The task that must be completed first
    pub depends_on_task_id: TaskId,

    /// Dependency type
    pub dependency_type: DependencyType,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

impl TaskDependency {
    pub fn new(task_id: TaskId, depends_on_task_id: TaskId, dependency_type: DependencyType) -> Self {
        Self {
            id: EntityId::new_v7(),
            task_id,
            depends_on_task_id,
            dependency_type,
            created_at: Utc::now(),
        }
    }
}

/// Dependency type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DependencyType {
    /// Must finish before this task can start
    FinishToStart,
    /// Must start before this task can start
    StartToStart,
    /// Must finish before this task can finish
    FinishToFinish,
    /// Must start before this task can finish
    StartToFinish,
    /// Related but not blocking
    Related,
}

/// Task comment
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskComment {
    /// Unique identifier
    pub id: EntityId,

    /// Task ID
    pub task_id: TaskId,

    /// Author user ID
    pub author_id: EntityId,

    /// Comment content (markdown)
    #[validate(length(min = 1, max = 50000))]
    pub content: String,

    /// Parent comment ID (for threading)
    pub parent_comment_id: Option<EntityId>,

    /// Mentions (user IDs)
    pub mentions: Vec<EntityId>,

    /// Is edited
    pub is_edited: bool,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,
}

impl TaskComment {
    pub fn new(task_id: TaskId, author_id: EntityId, content: String) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            task_id,
            author_id,
            content,
            parent_comment_id: None,
            mentions: Vec::new(),
            is_edited: false,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    pub fn new_reply(task_id: TaskId, author_id: EntityId, content: String, parent_comment_id: EntityId) -> Self {
        let mut comment = Self::new(task_id, author_id, content);
        comment.parent_comment_id = Some(parent_comment_id);
        comment
    }
}

/// Task checklist
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskChecklist {
    /// Unique identifier
    pub id: EntityId,

    /// Checklist title
    #[validate(length(min = 1, max = 200))]
    pub title: String,

    /// Checklist items
    pub items: Vec<TaskChecklistItem>,

    /// Position for ordering
    pub position: i32,
}

impl TaskChecklist {
    pub fn new(title: String) -> Self {
        Self {
            id: EntityId::new_v7(),
            title,
            items: Vec::new(),
            position: 0,
        }
    }
}

/// Task checklist item
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskChecklistItem {
    /// Unique identifier
    pub id: EntityId,

    /// Item content
    #[validate(length(min = 1, max = 1000))]
    pub content: String,

    /// Is completed
    pub is_completed: bool,

    /// Completed by user ID
    pub completed_by: Option<EntityId>,

    /// Completion timestamp
    pub completed_at: Option<DateTime<Utc>>,

    /// Position for ordering
    pub position: i32,
}

impl TaskChecklistItem {
    pub fn new(content: String) -> Self {
        Self {
            id: EntityId::new_v7(),
            content,
            is_completed: false,
            completed_by: None,
            completed_at: None,
            position: 0,
        }
    }

    pub fn toggle(&mut self, user_id: EntityId) {
        self.is_completed = !self.is_completed;
        if self.is_completed {
            self.completed_by = Some(user_id);
            self.completed_at = Some(Utc::now());
        } else {
            self.completed_by = None;
            self.completed_at = None;
        }
    }
}

/// Task label
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskLabel {
    /// Unique identifier
    pub id: EntityId,

    /// Label name
    #[validate(length(min = 1, max = 50))]
    pub name: String,

    /// Label color (hex)
    #[validate(regex(path = "COLOR_HEX_PATTERN"))]
    pub color: String,

    /// Label description
    pub description: Option<String>,
}

impl TaskLabel {
    pub fn new(name: String, color: String) -> Self {
        Self {
            id: EntityId::new_v7(),
            name,
            color,
            description: None,
        }
    }
}

/// Task attachment
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaskAttachment {
    /// Unique identifier
    pub id: EntityId,

    /// Task ID
    pub task_id: TaskId,

    /// File name
    pub file_name: String,

    /// File size (bytes)
    pub file_size: u64,

    /// MIME type
    pub mime_type: String,

    /// Storage path or URL
    pub storage_path: String,

    /// Uploaded by user ID
    pub uploaded_by: EntityId,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

impl TaskAttachment {
    pub fn new(
        task_id: TaskId,
        file_name: String,
        file_size: u64,
        mime_type: String,
        storage_path: String,
        uploaded_by: EntityId,
    ) -> Self {
        Self {
            id: EntityId::new_v7(),
            task_id,
            file_name,
            file_size,
            mime_type,
            storage_path,
            uploaded_by,
            created_at: Utc::now(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Test Task".to_string(),
            EntityId::new_v7(),
        );
        assert_eq!(task.status, TaskStatus::Inbox);
        assert_eq!(task.priority, TaskPriority::Medium);
        assert!(!task.is_deleted());
    }

    #[test]
    fn test_task_subtask() {
        let parent = Task::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Parent".to_string(),
            EntityId::new_v7(),
        );
        let subtask = Task::new_subtask(
            crate::workspace::WorkspaceId::new(),
            None,
            parent.id,
            "Subtask".to_string(),
            EntityId::new_v7(),
        );
        assert_eq!(subtask.parent_task_id, Some(parent.id));
    }

    #[test]
    fn test_task_status_transitions() {
        assert!(TaskStatus::Inbox.can_transition_to(TaskStatus::Todo));
        assert!(TaskStatus::InProgress.can_transition_to(TaskStatus::Done));
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::Inbox));
        assert!(TaskStatus::Cancelled.can_transition_to(TaskStatus::Inbox));
    }

    #[test]
    fn test_task_status_category() {
        assert_eq!(TaskStatus::Inbox.category(), TaskStatusCategory::Backlog);
        assert_eq!(TaskStatus::InProgress.category(), TaskStatusCategory::InProgress);
        assert_eq!(TaskStatus::Done.category(), TaskStatusCategory::Completed);
        assert_eq!(TaskStatus::Cancelled.category(), TaskStatusCategory::Cancelled);
    }

    #[test]
    fn test_task_checklist_progress() {
        let mut task = Task::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Test".to_string(),
            EntityId::new_v7(),
        );
        assert_eq!(task.checklist_progress(), 100);

        let mut checklist = TaskChecklist::new("Checklist".to_string());
        checklist.items.push(TaskChecklistItem::new("Item 1".to_string()));
        checklist.items.push(TaskChecklistItem::new("Item 2".to_string()));
        task.add_checklist(checklist);
        assert_eq!(task.checklist_progress(), 0);

        task.checklists[0].items[0].toggle(EntityId::new_v7());
        assert_eq!(task.checklist_progress(), 50);

        task.checklists[0].items[1].toggle(EntityId::new_v7());
        assert_eq!(task.checklist_progress(), 100);
    }

    #[test]
    fn test_task_dependency() {
        let task1 = Task::new(crate::workspace::WorkspaceId::new(), None, "Task 1".to_string(), EntityId::new_v7());
        let task2 = Task::new(crate::workspace::WorkspaceId::new(), None, "Task 2".to_string(), EntityId::new_v7());

        let dep = TaskDependency::new(task2.id, task1.id, DependencyType::FinishToStart);
        assert_eq!(dep.depends_on_task_id, task1.id);
    }
}