//! Document Commands
//!
//! Commands for managing documents.

use crate::StateExt;
use koreos_application::dto::{
    CreateDocumentDto, DocumentDto, DocumentListDto, UpdateDocumentDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Create a new document
#[command]
pub async fn create_document(
    state: State<'_, crate::AppState>,
    dto: CreateDocumentDto,
) -> Result<DocumentDto> {
    let app = state.application();
    app.create_document(dto).await
}

/// Get a document by ID
#[command]
pub async fn get_document(
    state: State<'_, crate::AppState>,
    id: String,
) -> Result<DocumentDto> {
    let app = state.application();
    app.get_document(&id).await
}

/// List documents with optional filters
#[command]
pub async fn list_documents(state: State<'_, crate::AppState>) -> Result<DocumentListDto> {
    let app = state.application();
    app.list_documents().await
}

/// Update a document
#[command]
pub async fn update_document(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateDocumentDto,
) -> Result<DocumentDto> {
    let app = state.application();
    app.update_document(&id, dto).await
}

/// Delete a document
#[command]
pub async fn delete_document(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_document(&id).await
}

/// Search documents
#[command]
pub async fn search_documents(
    state: State<'_, crate::AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<DocumentDto>> {
    let app = state.application();
    app.search_documents(&query, limit).await
}