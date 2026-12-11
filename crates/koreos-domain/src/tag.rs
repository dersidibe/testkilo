//! Tag Domain Entities

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, WorkspaceId};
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

/// Tag entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Tag {
    pub id: EntityId,
    pub workspace_id: WorkspaceId,
    pub name: String,
    #[validate(regex(path = "COLOR_HEX_PATTERN"))]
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
impl std::fmt::Display for TagCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TagCategory::General => write!(f, "general"),
            TagCategory::Priority => write!(f, "priority"),
            TagCategory::Status => write!(f, "status"),
            TagCategory::Type => write!(f, "type"),
            TagCategory::Component => write!(f, "component"),
            TagCategory::Team => write!(f, "team"),
            TagCategory::Feature => write!(f, "feature"),
            TagCategory::Bug => write!(f, "bug"),
            TagCategory::Enhancement => write!(f, "enhancement"),
            TagCategory::Documentation => write!(f, "documentation"),
            TagCategory::Custom => write!(f, "custom"),
        }
    }
}