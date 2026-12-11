//! Attachment Domain Entities

use chrono::{DateTime, Utc};
use koreos_common::id::{EntityId};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// Generic attachment entity
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Attachment {
    pub id: EntityId,
    pub entity_type: String,
    pub entity_id: EntityId,
    pub file_name: String,
    pub file_size: u64,
    pub mime_type: String,
    pub storage_path: String,
    pub storage_provider: StorageProvider,
    pub checksum: Option<String>,
    pub uploaded_by: EntityId,
    pub metadata: AttachmentMetadata,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Attachment {
    pub fn new(
        entity_type: String,
        entity_id: EntityId,
        file_name: String,
        file_size: u64,
        mime_type: String,
        storage_path: String,
        storage_provider: StorageProvider,
        uploaded_by: EntityId,
    ) -> Self {
        Self {
            id: EntityId::new_v7(),
            entity_type,
            entity_id,
            file_name,
            file_size,
            mime_type,
            storage_path,
            storage_provider,
            checksum: None,
            uploaded_by,
            metadata: AttachmentMetadata::default(),
            created_at: Utc::now(),
            deleted_at: None,
        }
    }
}

/// Storage provider
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StorageProvider {
    Local,
    S3,
    Gcs,
    Azure,
    Custom,
}
impl std::fmt::Display for StorageProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageProvider::Local => write!(f, "local"),
            StorageProvider::S3 => write!(f, "s3"),
            StorageProvider::Gcs => write!(f, "gcs"),
            StorageProvider::Azure => write!(f, "azure"),
            StorageProvider::Custom => write!(f, "custom"),
        }
    }
}

/// Attachment metadata
#[derive(Debug, Clone, Serialize, Deserialize, Validate, Default)]
pub struct AttachmentMetadata {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration: Option<f64>,
    pub pages: Option<u32>,
    pub author: Option<String>,
    pub title: Option<String>,
    pub subject: Option<String>,
    pub keywords: Vec<String>,
    pub custom: std::collections::HashMap<String, serde_json::Value>,
}

/// Attachment type (for categorization)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentType {
    Image,
    Document,
    Video,
    Audio,
    Archive,
    Code,
    Spreadsheet,
    Presentation,
    Pdf,
    Other,
}

impl AttachmentType {
    pub fn from_mime_type(mime_type: &str) -> Self {
        if mime_type.starts_with("image/") {
            AttachmentType::Image
        } else if mime_type.starts_with("video/") {
            AttachmentType::Video
        } else if mime_type.starts_with("audio/") {
            AttachmentType::Audio
        } else if mime_type == "application/pdf" {
            AttachmentType::Pdf
        } else if mime_type.contains("spreadsheet") || mime_type.contains("excel") || mime_type.contains("csv") {
            AttachmentType::Spreadsheet
        } else if mime_type.contains("presentation") || mime_type.contains("powerpoint") {
            AttachmentType::Presentation
        } else if mime_type.contains("zip") || mime_type.contains("tar") || mime_type.contains("gzip") || mime_type.contains("rar") {
            AttachmentType::Archive
        } else if mime_type.starts_with("text/") || mime_type.contains("code") || mime_type.contains("script") {
            AttachmentType::Code
        } else if mime_type == "application/msword" || mime_type.contains("document") {
            AttachmentType::Document
        } else {
            AttachmentType::Other
        }
    }
}