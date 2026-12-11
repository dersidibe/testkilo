//! Knowledge Domain Entities
//!
//! Knowledge management entities for collections, items, tags, and relations.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId, KnowledgeCollectionId, KnowledgeItemId, WorkspaceId};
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

/// Knowledge collection
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeCollection {
    /// Unique identifier
    pub id: KnowledgeCollectionId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Collection name
    #[validate(length(min = 1, max = 200))]
    pub name: String,

    /// Collection description
    #[validate(length(max = 5000))]
    pub description: Option<String>,

    /// Parent collection ID (for hierarchy)
    pub parent_id: Option<KnowledgeCollectionId>,

    /// Collection icon
    pub icon: Option<String>,

    /// Collection color (hex)
    #[validate(regex(path = "COLOR_HEX_PATTERN"))]
    pub color: Option<String>,

    /// Collection settings
    pub settings: KnowledgeCollectionSettings,

    /// Custom fields
    pub custom_fields: HashMap<String, serde_json::Value>,

    /// Position for ordering
    pub position: i32,

    /// Is archived
    pub is_archived: bool,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: u64,
}

impl KnowledgeCollection {
    /// Create a new knowledge collection
    pub fn new(
        workspace_id: WorkspaceId,
        name: String,
        description: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: KnowledgeCollectionId::new(),
            workspace_id,
            name,
            description,
            parent_id: None,
            icon: None,
            color: None,
            settings: KnowledgeCollectionSettings::default(),
            custom_fields: HashMap::new(),
            position: 0,
            is_archived: false,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }

    /// Create a sub-collection
    pub fn new_sub_collection(
        workspace_id: WorkspaceId,
        parent_id: KnowledgeCollectionId,
        name: String,
        description: Option<String>,
    ) -> Self {
        let mut collection = Self::new(workspace_id, name, description);
        collection.parent_id = Some(parent_id);
        collection
    }

    /// Check if deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Archive the collection
    pub fn archive(&mut self) {
        self.is_archived = true;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Restore archived collection
    pub fn restore(&mut self) {
        self.is_archived = false;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update info
    pub fn update(&mut self, name: Option<String>, description: Option<String>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(description) = description {
            self.description = Some(description);
        }
        self.updated_at = Utc::now();
        self.version += 1;
    }
}

/// Knowledge collection settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeCollectionSettings {
    /// Default template for new items
    pub default_template: Option<String>,

    /// Enable version history
    pub enable_versioning: bool,

    /// Maximum versions to keep
    pub max_versions: u32,

    /// Enable full-text search
    pub enable_search: bool,

    /// Default view mode
    pub default_view: KnowledgeViewMode,

    /// Require approval for publishing
    pub require_approval: bool,

    /// Allowed tags
    pub allowed_tags: Vec<String>,

    /// Custom schema for items
    pub item_schema: Option<serde_json::Value>,
}

impl Default for KnowledgeCollectionSettings {
    fn default() -> Self {
        Self {
            default_template: None,
            enable_versioning: true,
            max_versions: 50,
            enable_search: true,
            default_view: KnowledgeViewMode::List,
            require_approval: false,
            allowed_tags: Vec::new(),
            item_schema: None,
        }
    }
}

/// Knowledge view mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeViewMode {
    List,
    Grid,
    Graph,
    Table,
}

/// Knowledge item
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeItem {
    /// Unique identifier
    pub id: KnowledgeItemId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Collection ID
    pub collection_id: KnowledgeCollectionId,

    /// Item title
    #[validate(length(min = 1, max = 500))]
    pub title: String,

    /// Item content (markdown)
    #[validate(length(max = 1000000))]
    pub content: String,

    /// Item excerpt/summary
    #[validate(length(max = 1000))]
    pub excerpt: Option<String>,

    /// Item status
    pub status: KnowledgeItemStatus,

    /// Tags
    pub tags: Vec<String>,

    /// Backlinks (references from other items)
    pub backlinks: Vec<KnowledgeItemId>,

    /// Forward links (references to other items)
    pub links: Vec<KnowledgeItemId>,

    /// Author user ID
    pub author_id: EntityId,

    /// Last editor user ID
    pub last_editor_id: EntityId,

    /// Published at timestamp
    pub published_at: Option<DateTime<Utc>>,

    /// Featured image
    pub featured_image: Option<String>,

    /// Custom fields
    pub custom_fields: HashMap<String, serde_json::Value>,

    /// Item metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// SEO metadata
    pub seo: KnowledgeItemSeo,

    /// Word count
    pub word_count: u32,

    /// Reading time (minutes)
    pub reading_time: u32,

    /// Is pinned
    pub is_pinned: bool,

    /// Is published
    pub is_published: bool,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,

    /// Version for optimistic locking
    pub version: u64,
}

impl KnowledgeItem {
    /// Create a new knowledge item
    pub fn new(
        workspace_id: WorkspaceId,
        collection_id: KnowledgeCollectionId,
        title: String,
        content: String,
        author_id: EntityId,
    ) -> Self {
        let now = Utc::now();
        let word_count = count_words(&content);
        let reading_time = calculate_reading_time(word_count);
        Self {
            id: KnowledgeItemId::new(),
            workspace_id,
            collection_id,
            title,
            content,
            excerpt: None,
            status: KnowledgeItemStatus::Draft,
            tags: Vec::new(),
            backlinks: Vec::new(),
            links: Vec::new(),
            author_id,
            last_editor_id: author_id,
            published_at: None,
            featured_image: None,
            custom_fields: HashMap::new(),
            metadata: HashMap::new(),
            seo: KnowledgeItemSeo::default(),
            word_count,
            reading_time,
            is_pinned: false,
            is_published: false,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            version: 1,
        }
    }

    /// Check if deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Update content
    pub fn update_content(&mut self, content: String, editor_id: EntityId) {
        self.content = content;
        self.word_count = count_words(&self.content);
        self.reading_time = calculate_reading_time(self.word_count);
        self.last_editor_id = editor_id;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Update excerpt
    pub fn update_excerpt(&mut self, excerpt: Option<String>) {
        self.excerpt = excerpt;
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

    /// Add a link
    pub fn add_link(&mut self, target_id: KnowledgeItemId) {
        if !self.links.contains(&target_id) {
            self.links.push(target_id);
            self.updated_at = Utc::now();
            self.version += 1;
        }
    }

    /// Remove a link
    pub fn remove_link(&mut self, target_id: &KnowledgeItemId) {
        self.links.retain(|t| t != target_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Add a backlink
    pub fn add_backlink(&mut self, source_id: KnowledgeItemId) {
        if !self.backlinks.contains(&source_id) {
            self.backlinks.push(source_id);
            self.updated_at = Utc::now();
            self.version += 1;
        }
    }

    /// Remove a backlink
    pub fn remove_backlink(&mut self, source_id: &KnowledgeItemId) {
        self.backlinks.retain(|t| t != source_id);
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Publish the item
    pub fn publish(&mut self) {
        self.is_published = true;
        self.published_at = Some(Utc::now());
        self.status = KnowledgeItemStatus::Published;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Unpublish the item
    pub fn unpublish(&mut self) {
        self.is_published = false;
        self.status = KnowledgeItemStatus::Draft;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Archive the item
    pub fn archive(&mut self) {
        self.status = KnowledgeItemStatus::Archived;
        self.updated_at = Utc::now();
        self.version += 1;
    }

    /// Generate excerpt from content
    pub fn generate_excerpt(&mut self, max_length: usize) {
        let plain_text = strip_markdown(&self.content);
        self.excerpt = Some(truncate(&plain_text, max_length));
        self.updated_at = Utc::now();
        self.version += 1;
    }
}

/// Knowledge item status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeItemStatus {
    Draft,
    InReview,
    Published,
    Archived,
    Deleted,
}
impl std::fmt::Display for KnowledgeItemStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KnowledgeItemStatus::Draft => write!(f, "draft"),
            KnowledgeItemStatus::InReview => write!(f, "in_review"),
            KnowledgeItemStatus::Published => write!(f, "published"),
            KnowledgeItemStatus::Archived => write!(f, "archived"),
            KnowledgeItemStatus::Deleted => write!(f, "deleted"),
        }
    }
}

impl Default for KnowledgeItemStatus {
    fn default() -> Self {
        KnowledgeItemStatus::Draft
    }
}

/// Knowledge item SEO metadata
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct KnowledgeItemSeo {
    /// Meta title
    #[validate(length(max = 60))]
    pub meta_title: Option<String>,

    /// Meta description
    #[validate(length(max = 160))]
    pub meta_description: Option<String>,

    /// Canonical URL
    pub canonical_url: Option<String>,

    /// Open Graph title
    #[validate(length(max = 60))]
    pub og_title: Option<String>,

    /// Open Graph description
    #[validate(length(max = 160))]
    pub og_description: Option<String>,

    /// Open Graph image
    pub og_image: Option<String>,

    /// Twitter card type
    pub twitter_card: Option<String>,

    /// No index
    pub no_index: bool,

    /// No follow
    pub no_follow: bool,
}

/// Knowledge tag
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeTag {
    /// Unique identifier
    pub id: EntityId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Tag name
    #[validate(length(min = 1, max = 50))]
    pub name: String,

    /// Tag color (hex)
    #[validate(regex(path = "COLOR_HEX_PATTERN"))]
    pub color: Option<String>,

    /// Tag description
    pub description: Option<String>,

    /// Usage count
    pub usage_count: u32,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl KnowledgeTag {
    pub fn new(workspace_id: WorkspaceId, name: String) -> Self {
        let now = Utc::now();
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            name,
            color: None,
            description: None,
            usage_count: 0,
            created_at: now,
            updated_at: now,
        }
    }
}

/// Knowledge relation
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeRelation {
    /// Unique identifier
    pub id: EntityId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Source item ID
    pub source_id: KnowledgeItemId,

    /// Target item ID
    pub target_id: KnowledgeItemId,

    /// Relation type
    pub relation_type: KnowledgeRelationType,

    /// Relation metadata
    pub metadata: HashMap<String, serde_json::Value>,

    /// Created by user ID
    pub created_by: EntityId,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

impl KnowledgeRelation {
    pub fn new(
        workspace_id: WorkspaceId,
        source_id: KnowledgeItemId,
        target_id: KnowledgeItemId,
        relation_type: KnowledgeRelationType,
        created_by: EntityId,
    ) -> Self {
        Self {
            id: EntityId::new_v7(),
            workspace_id,
            source_id,
            target_id,
            relation_type,
            metadata: HashMap::new(),
            created_by,
            created_at: Utc::now(),
        }
    }
}

/// Knowledge relation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnowledgeRelationType {
    /// References another item
    References,
    /// Is referenced by another item
    ReferencedBy,
    /// Is a child of another item
    ChildOf,
    /// Is a parent of another item
    ParentOf,
    /// Is related to another item
    RelatedTo,
    /// Duplicates another item
    Duplicates,
    /// Is duplicated by another item
    DuplicatedBy,
    /// Blocks another item
    Blocks,
    /// Is blocked by another item
    BlockedBy,
    /// Custom relation
    Custom,
}

/// Knowledge item version
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct KnowledgeItemVersion {
    /// Unique identifier
    pub id: EntityId,

    /// Item ID
    pub item_id: KnowledgeItemId,

    /// Version number
    pub version: u32,

    /// Title at this version
    pub title: String,

    /// Content at this version
    pub content: String,

    /// Excerpt at this version
    pub excerpt: Option<String>,

    /// Editor user ID
    pub editor_id: EntityId,

    /// Change summary
    pub change_summary: Option<String>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

impl KnowledgeItemVersion {
    pub fn new(
        item_id: KnowledgeItemId,
        version: u32,
        title: String,
        content: String,
        excerpt: Option<String>,
        editor_id: EntityId,
        change_summary: Option<String>,
    ) -> Self {
        Self {
            id: EntityId::new_v7(),
            item_id,
            version,
            title,
            content,
            excerpt,
            editor_id,
            change_summary,
            created_at: Utc::now(),
        }
    }
}

/// Helper functions
fn count_words(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}

fn calculate_reading_time(word_count: u32) -> u32 {
    // Average reading speed: 200 words per minute
    (word_count as f64 / 200.0).ceil() as u32
}

fn strip_markdown(text: &str) -> String {
    // Simple markdown stripping - in production use a proper library
    let mut result = text.to_string();
    // Remove code blocks
    result = regex::Regex::new(r"```[\s\S]*?```").unwrap().replace_all(&result, "").to_string();
    result = regex::Regex::new(r"`[^`]+`").unwrap().replace_all(&result, "").to_string();
    // Remove headers
    result = regex::Regex::new(r"^#{1,6}\s+").unwrap().replace_all(&result, "").to_string();
    // Remove links but keep text
    result = regex::Regex::new(r"\[([^\]]+)\]\([^)]+\)").unwrap().replace_all(&result, "$1").to_string();
    // Remove images
    result = regex::Regex::new(r"!\[([^\]]*)\]\([^)]+\)").unwrap().replace_all(&result, "").to_string();
    // Remove emphasis
    result = regex::Regex::new(r"(\*\*|__)(.*?)\1").unwrap().replace_all(&result, "$2").to_string();
    result = regex::Regex::new(r"(\*|_)(.*?)\1").unwrap().replace_all(&result, "$2").to_string();
    // Remove strikethrough
    result = regex::Regex::new(r"~~(.*?)~~").unwrap().replace_all(&result, "$1").to_string();
    // Remove blockquotes
    result = regex::Regex::new(r"^>\s+").unwrap().replace_all(&result, "").to_string();
    // Remove horizontal rules
    result = regex::Regex::new(r"^[-*_]{3,}$").unwrap().replace_all(&result, "").to_string();
    result
}

fn truncate(text: &str, max_len: usize) -> String {
    if text.chars().count() <= max_len {
        text.to_string()
    } else {
        let truncated: String = text.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knowledge_collection_creation() {
        let collection = KnowledgeCollection::new(
            crate::workspace::WorkspaceId::new(),
            "My Collection".to_string(),
            Some("Description".to_string()),
        );
        assert!(!collection.is_deleted());
        assert_eq!(collection.version, 1);
    }

    #[test]
    fn test_knowledge_item_creation() {
        let item = KnowledgeItem::new(
            crate::workspace::WorkspaceId::new(),
            KnowledgeCollectionId::new(),
            "Test Item".to_string(),
            "Content here".to_string(),
            EntityId::new_v7(),
        );
        assert_eq!(item.status, KnowledgeItemStatus::Draft);
        assert!(!item.is_published);
        assert_eq!(item.word_count, 2);
    }

    #[test]
    fn test_knowledge_item_publish() {
        let mut item = KnowledgeItem::new(
            crate::workspace::WorkspaceId::new(),
            KnowledgeCollectionId::new(),
            "Test".to_string(),
            "Content".to_string(),
            EntityId::new_v7(),
        );
        item.publish();
        assert!(item.is_published);
        assert_eq!(item.status, KnowledgeItemStatus::Published);
        assert!(item.published_at.is_some());
    }

    #[test]
    fn test_knowledge_item_tags() {
        let mut item = KnowledgeItem::new(
            crate::workspace::WorkspaceId::new(),
            KnowledgeCollectionId::new(),
            "Test".to_string(),
            "Content".to_string(),
            EntityId::new_v7(),
        );
        item.add_tag("tag1".to_string());
        item.add_tag("tag2".to_string());
        assert_eq!(item.tags.len(), 2);
        item.remove_tag("tag1");
        assert_eq!(item.tags.len(), 1);
    }

    #[test]
    fn test_knowledge_item_links() {
        let mut item1 = KnowledgeItem::new(
            crate::workspace::WorkspaceId::new(),
            KnowledgeCollectionId::new(),
            "Item 1".to_string(),
            "Content".to_string(),
            EntityId::new_v7(),
        );
        let item2_id = KnowledgeItemId::new();

        item1.add_link(item2_id);
        assert_eq!(item1.links.len(), 1);
        assert_eq!(item1.links[0], item2_id);

        item1.remove_link(&item2_id);
        assert_eq!(item1.links.len(), 0);
    }

    #[test]
    fn test_word_count() {
        assert_eq!(count_words("hello world"), 2);
        assert_eq!(count_words("  multiple   spaces  "), 2);
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn test_reading_time() {
        assert_eq!(calculate_reading_time(0), 0);
        assert_eq!(calculate_reading_time(100), 1);
        assert_eq!(calculate_reading_time(200), 1);
        assert_eq!(calculate_reading_time(201), 2);
    }
}