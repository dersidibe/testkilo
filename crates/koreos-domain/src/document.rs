//! Document Domain Entities
//!
//! Document management entities for structured documents with versioning.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use koreos_common::id::{DocumentId, EntityId, ProjectId, WorkspaceId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Document entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Document {
    /// Unique identifier
    pub id: DocumentId,

    /// Workspace ID
    pub workspace_id: WorkspaceId,

    /// Project ID (optional)
    pub project_id: Option<ProjectId>,

    /// Document title
    #[validate(length(min = 1, max = 500))]
    pub title: String,

    /// Document content (markdown)
    #[validate(length(max = 1000000))]
    pub content: String,

    /// Document description/summary
    #[validate(length(max = 5000))]
    pub description: Option<String>,

    /// Document type
    pub document_type: DocumentType,

    /// Document status
    pub status: DocumentStatus,

    /// Author user ID
    pub author_id: EntityId,

    /// Last editor user ID
    pub last_editor_id: EntityId,

    /// Tags
    pub tags: Vec<String>,

    /// Custom fields
    pub custom_fields: HashMap<String, serde_json::Value>,

    /// Document metadata
    pub metadata: DocumentMetadata,

    /// Document settings
    pub settings: DocumentSettings,

    /// Current version
    pub version: u32,

    /// Is published
    pub is_published: bool,

    /// Published at timestamp
    pub published_at: Option<DateTime<Utc>>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Soft deletion timestamp
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Document {
    /// Create a new document
    pub fn new(
        workspace_id: WorkspaceId,
        project_id: Option<ProjectId>,
        title: String,
        content: String,
        author_id: EntityId,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: DocumentId::new(),
            workspace_id,
            project_id,
            title,
            content,
            description: None,
            document_type: DocumentType::Markdown,
            status: DocumentStatus::Draft,
            author_id,
            last_editor_id: author_id,
            tags: Vec::new(),
            custom_fields: HashMap::new(),
            metadata: DocumentMetadata::default(),
            settings: DocumentSettings::default(),
            version: 1,
            is_published: false,
            published_at: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        }
    }

    /// Check if deleted
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    /// Update content
    pub fn update_content(&mut self, content: String, editor_id: EntityId) {
        self.content = content;
        self.last_editor_id = editor_id;
        self.updated_at = Utc::now();
    }

    /// Update title
    pub fn update_title(&mut self, title: String) {
        self.title = title;
        self.updated_at = Utc::now();
    }

    /// Add a tag
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.updated_at = Utc::now();
        }
    }

    /// Remove a tag
    pub fn remove_tag(&mut self, tag: &str) {
        self.tags.retain(|t| t != tag);
        self.updated_at = Utc::now();
    }

    /// Publish the document
    pub fn publish(&mut self) {
        self.is_published = true;
        self.published_at = Some(Utc::now());
        self.status = DocumentStatus::Published;
        self.updated_at = Utc::now();
    }

    /// Unpublish the document
    pub fn unpublish(&mut self) {
        self.is_published = false;
        self.status = DocumentStatus::Draft;
        self.updated_at = Utc::now();
    }

    /// Archive the document
    pub fn archive(&mut self) {
        self.status = DocumentStatus::Archived;
        self.updated_at = Utc::now();
    }

    /// Increment version
    pub fn increment_version(&mut self) {
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

/// Document type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentType {
    Markdown,
    Text,
    Code,
    Specification,
    Requirements,
    Design,
    Architecture,
    MeetingNotes,
    DecisionLog,
    Runbook,
    Custom,
}
impl std::fmt::Display for DocumentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocumentType::Markdown => write!(f, "markdown"),
            DocumentType::Text => write!(f, "text"),
            DocumentType::Code => write!(f, "code"),
            DocumentType::Specification => write!(f, "specification"),
            DocumentType::Requirements => write!(f, "requirements"),
            DocumentType::Design => write!(f, "design"),
            DocumentType::Architecture => write!(f, "architecture"),
            DocumentType::MeetingNotes => write!(f, "meeting_notes"),
            DocumentType::DecisionLog => write!(f, "decision_log"),
            DocumentType::Runbook => write!(f, "runbook"),
            DocumentType::Custom => write!(f, "custom"),
        }
    }
}

impl Default for DocumentType {
    fn default() -> Self {
        DocumentType::Markdown
    }
}

/// Document status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentStatus {
    Draft,
    InReview,
    Published,
    Archived,
    Deleted,
}
impl std::fmt::Display for DocumentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocumentStatus::Draft => write!(f, "draft"),
            DocumentStatus::InReview => write!(f, "in_review"),
            DocumentStatus::Published => write!(f, "published"),
            DocumentStatus::Archived => write!(f, "archived"),
            DocumentStatus::Deleted => write!(f, "deleted"),
        }
    }
}

impl Default for DocumentStatus {
    fn default() -> Self {
        DocumentStatus::Draft
    }
}

/// Document metadata
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct DocumentMetadata {
    /// Word count
    pub word_count: u32,

    /// Character count
    pub char_count: u32,

    /// Reading time (minutes)
    pub reading_time: u32,

    /// Language code (ISO 639-1)
    pub language: Option<String>,

    /// Frontmatter (YAML/TOML)
    pub frontmatter: Option<serde_json::Value>,

    /// Table of contents
    pub table_of_contents: Vec<DocumentTocEntry>,

    /// Links in document
    pub links: Vec<DocumentLink>,

    /// Images in document
    pub images: Vec<DocumentImage>,

    /// Code blocks
    pub code_blocks: Vec<DocumentCodeBlock>,

    /// Custom metadata
    pub custom: HashMap<String, serde_json::Value>,
}

/// Table of contents entry
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DocumentTocEntry {
    /// Heading level (1-6)
    #[validate(range(min = 1, max = 6))]
    pub level: u8,

    /// Heading text
    pub text: String,

    /// Anchor ID
    pub anchor: String,
}

/// Document link
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DocumentLink {
    /// Link text
    pub text: String,

    /// Link URL
    pub url: String,

    /// Is internal link
    pub is_internal: bool,

    /// Target document ID (if internal)
    pub target_document_id: Option<DocumentId>,
}

/// Document image
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DocumentImage {
    /// Image alt text
    pub alt: String,

    /// Image URL/path
    pub url: String,

    /// Image width
    pub width: Option<u32>,

    /// Image height
    pub height: Option<u32>,
}

/// Document code block
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DocumentCodeBlock {
    /// Programming language
    pub language: Option<String>,

    /// Code content
    pub code: String,

    /// Line count
    pub line_count: u32,
}

/// Document settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct DocumentSettings {
    /// Enable table of contents
    pub enable_toc: bool,

    /// Enable line numbers for code blocks
    pub enable_line_numbers: bool,

    /// Enable copy button for code blocks
    pub enable_copy_button: bool,

    /// Theme for rendering
    pub theme: Option<String>,

    /// Custom CSS
    pub custom_css: Option<String>,

    /// Export settings
    pub export: DocumentExportSettings,
}

/// Document export settings
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct DocumentExportSettings {
    /// Include table of contents in export
    pub include_toc: bool,

    /// Include metadata in export
    pub include_metadata: bool,

    /// Page size for PDF
    pub page_size: Option<String>,

    /// Margins for PDF
    pub margins: Option<String>,
}

/// Document version
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DocumentVersion {
    /// Unique identifier
    pub id: EntityId,

    /// Document ID
    pub document_id: DocumentId,

    /// Version number
    pub version: u32,

    /// Title at this version
    pub title: String,

    /// Content at this version
    pub content: String,

    /// Description at this version
    pub description: Option<String>,

    /// Editor user ID
    pub editor_id: EntityId,

    /// Change summary
    pub change_summary: Option<String>,

    /// Change type
    pub change_type: DocumentChangeType,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

impl DocumentVersion {
    pub fn new(
        document_id: DocumentId,
        version: u32,
        title: String,
        content: String,
        description: Option<String>,
        editor_id: EntityId,
        change_summary: Option<String>,
        change_type: DocumentChangeType,
    ) -> Self {
        Self {
            id: EntityId::new_v7(),
            document_id,
            version,
            title,
            content,
            description,
            editor_id,
            change_summary,
            change_type,
            created_at: Utc::now(),
        }
    }
}

/// Document change type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentChangeType {
    Create,
    Update,
    Publish,
    Unpublish,
    Archive,
    Restore,
    Revert,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_creation() {
        let doc = Document::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Test Doc".to_string(),
            "# Hello\n\nContent".to_string(),
            EntityId::new_v7(),
        );
        assert_eq!(doc.document_type, DocumentType::Markdown);
        assert_eq!(doc.status, DocumentStatus::Draft);
        assert!(!doc.is_published);
        assert_eq!(doc.version, 1);
    }

    #[test]
    fn test_document_publish() {
        let mut doc = Document::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Test".to_string(),
            "Content".to_string(),
            EntityId::new_v7(),
        );
        doc.publish();
        assert!(doc.is_published);
        assert_eq!(doc.status, DocumentStatus::Published);
        assert!(doc.published_at.is_some());
    }

    #[test]
    fn test_document_tags() {
        let mut doc = Document::new(
            crate::workspace::WorkspaceId::new(),
            None,
            "Test".to_string(),
            "Content".to_string(),
            EntityId::new_v7(),
        );
        doc.add_tag("tag1".to_string());
        doc.add_tag("tag2".to_string());
        assert_eq!(doc.tags.len(), 2);
        doc.remove_tag("tag1");
        assert_eq!(doc.tags.len(), 1);
    }

    #[test]
    fn test_document_version() {
        let version = DocumentVersion::new(
            DocumentId::new(),
            1,
            "Title".to_string(),
            "Content".to_string(),
            None,
            EntityId::new_v7(),
            Some("Initial version".to_string()),
            DocumentChangeType::Create,
        );
        assert_eq!(version.version, 1);
        assert_eq!(version.change_type, DocumentChangeType::Create);
    }
}