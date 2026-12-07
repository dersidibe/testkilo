//! Search Commands
//!
//! Commands for global search across all entities.

use crate::StateExt;
use koreos_application::dto::{GlobalSearchDto, SearchResultDto, SearchSuggestionDto};
use koreos_common::Result;
use tauri::{command, State};

/// Global search across all entity types
#[command]
pub async fn global_search(
    state: State<'_, crate::AppState>,
    query: String,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<GlobalSearchDto> {
    let app = state.application();
    app.global_search(&query, limit, offset).await
}

/// Get search suggestions for autocomplete
#[command]
pub async fn search_suggestions(
    state: State<'_, crate::AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SearchSuggestionDto>> {
    let app = state.application();
    app.search_suggestions(&query, limit).await
}