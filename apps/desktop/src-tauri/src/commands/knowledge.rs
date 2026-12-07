//! Knowledge Commands
//!
//! Commands for managing knowledge collections and items.

use crate::StateExt;
use koreos_application::dto::{
    CreateCollectionDto, CreateItemDto, KnowledgeCollectionDto, KnowledgeItemDto,
    KnowledgeItemListDto, KnowledgeListDto, UpdateCollectionDto, UpdateItemDto,
};
use koreos_common::Result;
use tauri::{command, State};

/// Create a new knowledge collection
#[command]
pub async fn create_collection(
    state: State<'_, crate::AppState>,
    dto: CreateCollectionDto,
) -> Result<KnowledgeCollectionDto> {
    let app = state.application();
    app.create_collection(dto).await
}

/// Get a knowledge collection by ID
#[command]
pub async fn get_collection(
    state: State<'_, crate::AppState>,
    id: String,
) -> Result<KnowledgeCollectionDto> {
    let app = state.application();
    app.get_collection(&id).await
}

/// List knowledge collections
#[command]
pub async fn list_collections(state: State<'_, crate::AppState>) -> Result<KnowledgeListDto> {
    let app = state.application();
    app.list_collections().await
}

/// Update a knowledge collection
#[command]
pub async fn update_collection(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateCollectionDto,
) -> Result<KnowledgeCollectionDto> {
    let app = state.application();
    app.update_collection(&id, dto).await
}

/// Delete a knowledge collection
#[command]
pub async fn delete_collection(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_collection(&id).await
}

/// Create a new knowledge item
#[command]
pub async fn create_item(
    state: State<'_, crate::AppState>,
    dto: CreateItemDto,
) -> Result<KnowledgeItemDto> {
    let app = state.application();
    app.create_item(dto).await
}

/// Get a knowledge item by ID
#[command]
pub async fn get_item(state: State<'_, crate::AppState>, id: String) -> Result<KnowledgeItemDto> {
    let app = state.application();
    app.get_item(&id).await
}

/// List knowledge items with optional filters
#[command]
pub async fn list_items(state: State<'_, crate::AppState>) -> Result<KnowledgeItemListDto> {
    let app = state.application();
    app.list_items().await
}

/// Update a knowledge item
#[command]
pub async fn update_item(
    state: State<'_, crate::AppState>,
    id: String,
    dto: UpdateItemDto,
) -> Result<KnowledgeItemDto> {
    let app = state.application();
    app.update_item(&id, dto).await
}

/// Delete a knowledge item
#[command]
pub async fn delete_item(state: State<'_, crate::AppState>, id: String) -> Result<()> {
    let app = state.application();
    app.delete_item(&id).await
}

/// Search knowledge items
#[command]
pub async fn search_items(
    state: State<'_, crate::AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<KnowledgeItemDto>> {
    let app = state.application();
    app.search_items(&query, limit).await
}