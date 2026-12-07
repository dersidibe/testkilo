//! Pagination Utilities
//!
//! This module provides pagination types and utilities for consistent
//! pagination across the application.

use std::ops::Range;

use serde::{Deserialize, Serialize};
use validator::Validate;

/// Page request parameters
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(default)]
pub struct PageRequest {
    /// Page number (1-indexed)
    #[validate(range(min = 1))]
    pub page: u32,

    /// Number of items per page
    #[validate(range(min = 1, max = 1000))]
    pub per_page: u32,

    /// Sort field
    pub sort_by: Option<String>,

    /// Sort direction
    #[serde(rename = "sortOrder")]
    pub sort_order: SortOrder,
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 20,
            sort_by: None,
            sort_order: SortOrder::Desc,
        }
    }
}

impl PageRequest {
    /// Create a new page request with defaults
    pub fn new() -> Self {
        Self::default()
    }

    /// Create with specific page and per_page
    pub fn with_page(page: u32, per_page: u32) -> Self {
        Self {
            page: page.max(1),
            per_page: per_page.clamp(1, 1000),
            ..Default::default()
        }
    }

    /// Get the offset for database queries (0-indexed)
    pub fn offset(&self) -> u32 {
        (self.page - 1) * self.per_page
    }

    /// Get the limit for database queries
    pub fn limit(&self) -> u32 {
        self.per_page
    }

    /// Get the range for slice operations
    pub fn range(&self) -> Range<usize> {
        let start = self.offset() as usize;
        let end = start + self.per_page as usize;
        start..end
    }

    /// Set sort field
    pub fn sort_by(mut self, field: impl Into<String>) -> Self {
        self.sort_by = Some(field.into());
        self
    }

    /// Set sort order
    pub fn sort_order(mut self, order: SortOrder) -> Self {
        self.sort_order = order;
        self
    }
}

/// Sort order
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Asc,
    Desc,
}

impl Default for SortOrder {
    fn default() -> Self {
        SortOrder::Desc
    }
}

impl fmt::Display for SortOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SortOrder::Asc => write!(f, "ASC"),
            SortOrder::Desc => write!(f, "DESC"),
        }
    }
}

use std::fmt;

/// Page response with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageResponse<T> {
    /// Items on this page
    pub items: Vec<T>,

    /// Total number of items across all pages
    pub total: u64,

    /// Current page number (1-indexed)
    pub page: u32,

    /// Number of items per page
    pub per_page: u32,

    /// Total number of pages
    pub total_pages: u32,

    /// Whether there is a next page
    pub has_next: bool,

    /// Whether there is a previous page
    pub has_prev: bool,
}

impl<T> PageResponse<T> {
    /// Create a new page response
    pub fn new(items: Vec<T>, total: u64, request: &PageRequest) -> Self {
        let per_page = request.per_page as u64;
        let total_pages = if per_page > 0 {
            ((total + per_page - 1) / per_page) as u32
        } else {
            0
        };

        let page = request.page;
        let has_next = page < total_pages;
        let has_prev = page > 1;

        Self {
            items,
            total,
            page,
            per_page: request.per_page,
            total_pages,
            has_next,
            has_prev,
        }
    }

    /// Create an empty page response
    pub fn empty(request: &PageRequest) -> Self {
        Self::new(Vec::new(), 0, request)
    }

    /// Map items to a different type
    pub fn map<U, F>(self, f: F) -> PageResponse<U>
    where
        F: FnMut(T) -> U,
    {
        PageResponse {
            items: self.items.into_iter().map(f).collect(),
            total: self.total,
            page: self.page,
            per_page: self.per_page,
            total_pages: self.total_pages,
            has_next: self.has_next,
            has_prev: self.has_prev,
        }
    }

    /// Check if the page is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get the number of items on this page
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

/// Pagination helper trait for repositories
pub trait Pagination {
    type Item;

    /// Apply pagination to a query result
    fn paginate(&self, request: &PageRequest) -> PageResponse<Self::Item>;
}

/// Cursor-based pagination for large datasets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorRequest {
    /// Cursor for next page (opaque string)
    pub cursor: Option<String>,

    /// Number of items per page
    #[serde(default = "default_cursor_limit")]
    pub limit: u32,

    /// Sort direction
    pub direction: CursorDirection,
}

fn default_cursor_limit() -> u32 {
    20
}

impl Default for CursorRequest {
    fn default() -> Self {
        Self {
            cursor: None,
            limit: default_cursor_limit(),
            direction: CursorDirection::Forward,
        }
    }
}

/// Cursor direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorDirection {
    Forward,
    Backward,
}

/// Cursor-based page response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorResponse<T> {
    /// Items on this page
    pub items: Vec<T>,

    /// Cursor for next page
    pub next_cursor: Option<String>,

    /// Cursor for previous page
    pub prev_cursor: Option<String>,

    /// Whether there are more items
    pub has_more: bool,
}

impl<T> CursorResponse<T> {
    /// Create a new cursor response
    pub fn new(items: Vec<T>, next_cursor: Option<String>, prev_cursor: Option<String>, has_more: bool) -> Self {
        Self {
            items,
            next_cursor,
            prev_cursor,
            has_more,
        }
    }

    /// Create an empty cursor response
    pub fn empty() -> Self {
        Self::new(Vec::new(), None, None, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_request_defaults() {
        let req = PageRequest::default();
        assert_eq!(req.page, 1);
        assert_eq!(req.per_page, 20);
        assert_eq!(req.sort_order, SortOrder::Desc);
    }

    #[test]
    fn test_page_request_offset() {
        let req = PageRequest::with_page(1, 20);
        assert_eq!(req.offset(), 0);

        let req = PageRequest::with_page(2, 20);
        assert_eq!(req.offset(), 20);

        let req = PageRequest::with_page(3, 10);
        assert_eq!(req.offset(), 20);
    }

    #[test]
    fn test_page_response() {
        let items = vec![1, 2, 3, 4, 5];
        let req = PageRequest::with_page(1, 2);
        let resp = PageResponse::new(items, 10, &req);

        assert_eq!(resp.items, vec![1, 2]);
        assert_eq!(resp.total, 10);
        assert_eq!(resp.page, 1);
        assert_eq!(resp.per_page, 2);
        assert_eq!(resp.total_pages, 5);
        assert!(resp.has_next);
        assert!(!resp.has_prev);
    }

    #[test]
    fn test_page_response_last_page() {
        let items = vec![9, 10];
        let req = PageRequest::with_page(5, 2);
        let resp = PageResponse::new(items, 10, &req);

        assert_eq!(resp.page, 5);
        assert!(!resp.has_next);
        assert!(resp.has_prev);
    }

    #[test]
    fn test_page_response_map() {
        let items = vec![1, 2, 3];
        let req = PageRequest::with_page(1, 10);
        let resp = PageResponse::new(items, 3, &req);

        let mapped = resp.map(|x| x * 2);
        assert_eq!(mapped.items, vec![2, 4, 6]);
        assert_eq!(mapped.total, 3);
    }
}