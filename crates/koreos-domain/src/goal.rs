//! Goal and Milestone Domain Entities

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, ProjectId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Goal entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Goal {
    pub id: EntityId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub status: GoalStatus,
    pub priority: crate::project::ProjectPriority,
    pub owner_id: EntityId,
    pub start_date: Option<DateTime<Utc>>,
    pub target_date: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub metrics: Vec<GoalMetric>,
    pub tags: Vec<String>,
    pub custom_fields: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

impl Goal {
    pub fn new(workspace_id: WorkspaceId, name: String, owner_id: EntityId) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            name,
            description: None,
            status: GoalStatus::Planning,
            priority: crate::project::ProjectPriority::Medium,
            owner_id,
            start_date: None,
            target_date: None,
            completed_at: None,
            metrics: Vec::new(),
            tags: Vec::new(),
            custom_fields: HashMap::new(),
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }
}

/// Goal status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Planning,
    Active,
    OnHold,
    Completed,
    Cancelled,
    Archived,
}

/// Goal metric
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct GoalMetric {
    pub id: EntityId,
    pub name: String,
    pub target_value: f64,
    pub current_value: f64,
    pub unit: String,
    pub metric_type: GoalMetricType,
}

/// Goal metric type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalMetricType {
    Count,
    Percentage,
    Currency,
    Duration,
    Custom,
}

/// Milestone entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Milestone {
    pub id: EntityId,
    pub workspace_id: WorkspaceId,
    pub project_id: Option<ProjectId>,
    pub goal_id: Option<EntityId>,
    pub name: String,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    pub status: MilestoneStatus,
    pub due_date: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: u64,
}

impl Milestone {
    pub fn new(workspace_id: WorkspaceId, name: String) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            project_id: None,
            goal_id: None,
            name,
            description: None,
            status: MilestoneStatus::Planning,
            due_date: None,
            completed_at: None,
            tags: Vec::new(),
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }
}

/// Milestone status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneStatus {
    Planning,
    Active,
    Completed,
    Overdue,
    Cancelled,
}

/// Goal progress
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalProgress {
    pub goal_id: EntityId,
    pub overall_progress: f64,
    pub metrics_progress: Vec<MetricProgress>,
    pub last_calculated: DateTime<Utc>,
}

/// Metric progress
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricProgress {
    pub metric_id: EntityId,
    pub progress: f64,
    pub is_on_track: bool,
}

/// Project milestone relation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMilestoneRelation {
    pub id: EntityId,
    pub project_id: ProjectId,
    pub milestone_id: EntityId,
    pub relation_type: MilestoneRelationType,
    pub created_at: DateTime<Utc>,
}

/// Milestone relation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneRelationType {
    Contains,
    DependsOn,
    Blocks,
    Related,
}