//! SQLite Repository Base

use koreos_infrastructure::database::DatabasePool;
use sqlx::{SqlitePool, FromRow};
use std::sync::Arc;

/// Base SQLite repository with common query helpers
pub struct SqliteRepository {
    pool: Arc<SqlitePool>,
}

impl SqliteRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self {
            pool: Arc::new(pool.pool().clone()),
        }
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

/// Trait for entities that can be loaded from SQLite rows
pub trait SqliteEntity: Sized + Send + Sync {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error>;
}

/// Pagination helper for SQLite queries
pub struct Pagination {
    pub page: u32,
    pub per_page: u32,
}

impl Pagination {
    pub fn new(page: u32, per_page: u32) -> Self {
        Self {
            page: page.max(1),
            per_page: per_page.clamp(1, 1000),
        }
    }

    pub fn offset(&self) -> u32 {
        (self.page - 1) * self.per_page
    }

    pub fn limit(&self) -> u32 {
        self.per_page
    }

    pub fn to_sql(&self) -> String {
        format!("LIMIT {} OFFSET {}", self.limit(), self.offset())
    }
}

/// Sort helper for SQLite queries
pub struct Sort {
    pub field: String,
    pub order: SortOrder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

impl Sort {
    pub fn new(field: impl Into<String>, order: SortOrder) -> Self {
        Self {
            field: field.into(),
            order,
        }
    }

    pub fn to_sql(&self) -> String {
        format!("ORDER BY {} {}", self.field, match self.order {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        })
    }
}

/// Filter helper for SQLite queries
pub struct Filter {
    pub field: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterOperator {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Like,
    ILike,
    In,
    NotIn,
    IsNull,
    IsNotNull,
}

impl Filter {
    pub fn eq(field: impl Into<String>, value: impl serde::Serialize) -> Self {
        Self {
            field: field.into(),
            operator: FilterOperator::Eq,
            value: serde_json::to_value(value).unwrap(),
        }
    }

    pub fn like(field: impl Into<String>, pattern: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            operator: FilterOperator::Like,
            value: serde_json::Value::String(pattern.into()),
        }
    }

    pub fn in_list(field: impl Into<String>, values: Vec<impl serde::Serialize>) -> Self {
        Self {
            field: field.into(),
            operator: FilterOperator::In,
            value: serde_json::to_value(values).unwrap(),
        }
    }

    pub fn to_sql(&self) -> String {
        match self.operator {
            FilterOperator::Eq => format!("{} = ?", self.field),
            FilterOperator::Ne => format!("{} != ?", self.field),
            FilterOperator::Gt => format!("{} > ?", self.field),
            FilterOperator::Gte => format!("{} >= ?", self.field),
            FilterOperator::Lt => format!("{} < ?", self.field),
            FilterOperator::Lte => format!("{} <= ?", self.field),
            FilterOperator::Like => format!("{} LIKE ?", self.field),
            FilterOperator::ILike => format!("{} LIKE ?", self.field), // SQLite doesn't have ILIKE by default
            FilterOperator::In => {
                let len = self.value.as_array().map(|a| a.len()).unwrap_or(0);
                format!("{} IN ({})", self.field, (0..len).map(|_| "?").collect::<Vec<_>>().join(","))
            },
            FilterOperator::NotIn => {
                let len = self.value.as_array().map(|a| a.len()).unwrap_or(0);
                format!("{} NOT IN ({})", self.field, (0..len).map(|_| "?").collect::<Vec<_>>().join(","))
            },
            FilterOperator::IsNull => format!("{} IS NULL", self.field),
            FilterOperator::IsNotNull => format!("{} IS NOT NULL", self.field),
        }
    }

    pub fn bind_values(&self) -> Vec<serde_json::Value> {
        match self.operator {
            FilterOperator::In | FilterOperator::NotIn => {
                self.value.as_array().unwrap_or(&vec![]).clone()
            }
            FilterOperator::IsNull | FilterOperator::IsNotNull => vec![],
            _ => vec![self.value.clone()],
        }
    }
}

/// Query builder for SQLite
pub struct QueryBuilder {
    table: String,
    columns: Vec<String>,
    filters: Vec<Filter>,
    sorts: Vec<Sort>,
    pagination: Option<Pagination>,
    base_query: String,
}

impl QueryBuilder {
    pub fn new(table: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            columns: vec!["*".to_string()],
            filters: Vec::new(),
            sorts: Vec::new(),
            pagination: None,
            base_query: String::new(),
        }
    }

    pub fn columns(mut self, columns: Vec<impl Into<String>>) -> Self {
        self.columns = columns.into_iter().map(Into::into).collect();
        self
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    pub fn sort(mut self, sort: Sort) -> Self {
        self.sorts.push(sort);
        self
    }

    pub fn paginate(mut self, pagination: Pagination) -> Self {
        self.pagination = Some(pagination);
        self
    }

    pub fn build_select(&self) -> String {
        let mut query = format!("SELECT {} FROM {}", self.columns.join(", "), self.table);

        if !self.filters.is_empty() {
            let conditions: Vec<String> = self.filters.iter().map(|f| f.to_sql()).collect();
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        if !self.sorts.is_empty() {
            let sort_clauses: Vec<String> = self.sorts.iter().map(|s| s.to_sql()).collect();
            query.push_str(" ");
            query.push_str(&sort_clauses.join(", "));
        }

        if let Some(pagination) = &self.pagination {
            query.push_str(" ");
            query.push_str(&pagination.to_sql());
        }

        query
    }

    pub fn build_count(&self) -> String {
        let mut query = format!("SELECT COUNT(*) FROM {}", self.table);

        if !self.filters.is_empty() {
            let conditions: Vec<String> = self.filters.iter().map(|f| f.to_sql()).collect();
            query.push_str(" WHERE ");
            query.push_str(&conditions.join(" AND "));
        }

        query
    }

    pub fn collect_bind_values(&self) -> Vec<serde_json::Value> {
        self.filters.iter().flat_map(|f| f.bind_values()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pagination() {
        let p = Pagination::new(1, 20);
        assert_eq!(p.offset(), 0);
        assert_eq!(p.limit(), 20);
        assert_eq!(p.to_sql(), "LIMIT 20 OFFSET 0");

        let p = Pagination::new(2, 10);
        assert_eq!(p.offset(), 10);
        assert_eq!(p.limit(), 10);
        assert_eq!(p.to_sql(), "LIMIT 10 OFFSET 10");
    }

    #[test]
    fn test_sort() {
        let s = Sort::new("created_at", SortOrder::Desc);
        assert_eq!(s.to_sql(), "ORDER BY created_at DESC");

        let s = Sort::new("name", SortOrder::Asc);
        assert_eq!(s.to_sql(), "ORDER BY name ASC");
    }

    #[test]
    fn test_filter() {
        let f = Filter::eq("name", "test");
        assert_eq!(f.to_sql(), "name = ?");
        assert_eq!(f.bind_values(), vec![serde_json::Value::String("test".to_string())]);

        let f = Filter::like("title", "%test%");
        assert_eq!(f.to_sql(), "title LIKE ?");

        let f = Filter::in_list("id", vec![1, 2, 3]);
        assert_eq!(f.to_sql(), "id IN (?,?,?)");
        assert_eq!(f.bind_values().len(), 3);
    }

    #[test]
    fn test_query_builder() {
        let q = QueryBuilder::new("users")
            .columns(vec!["id", "name", "email"])
            .filter(Filter::eq("active", true))
            .filter(Filter::like("name", "%john%"))
            .sort(Sort::new("created_at", SortOrder::Desc))
            .paginate(Pagination::new(1, 20));

        let sql = q.build_select();
        assert!(sql.contains("SELECT id, name, email FROM users"));
        assert!(sql.contains("WHERE active = ? AND name LIKE ?"));
        assert!(sql.contains("ORDER BY created_at DESC"));
        assert!(sql.contains("LIMIT 20 OFFSET 0"));

        let count_sql = q.build_count();
        assert!(count_sql.contains("SELECT COUNT(*) FROM users"));
        assert!(count_sql.contains("WHERE active = ? AND name LIKE ?"));
    }
}