//! Tag Domain Entities

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Tag entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Tag {
    pub id: EntityId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(regex(path = "crate::validation::patterns::COLOR_HEX"))]
    pub color: Option<String>,
    pub description: Option<String>,
    pub category: TagCategory,
    pub usage_count: u32,
    pub is_system: bool,
    pub created_by: EntityId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Tag {
    pub fn new(workspace_id: WorkspaceId, name: String, category: TagCategory, created_by: EntityId) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            name,
            color: None,
            description: None,
            category,
            usage_count: 0,
            is_system: false,
            created_by,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Tag category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TagCategory {
    General,
    Priority,
    Status,
    Type,
    Component,
    Team,
    Feature,
    Bug,
    Enhancement,
    Documentation,
    Custom,
}