//! Database Migrations
//!
//! SQLx migrations for the KoreOS database schema.

use sqlx::migrate::Migrator;

/// Get the SQLx migrator for KoreOS
pub fn get_migrations() -> Migrator {
    sqlx::migrate!("./migrations")
}

/// Migration SQL files should be placed in the migrations directory
/// with the naming convention: {version}_{description}.sql
///
/// Example migrations:
///
/// 0001_create_workspaces.sql
/// 0002_create_projects.sql
/// 0003_create_tasks.sql
/// 0004_create_knowledge.sql
/// 0005_create_documents.sql
/// 0006_create_agents.sql
/// 0007_create_workflows.sql
/// 0008_create_integrations.sql
/// 0009_create_plugins.sql
/// 0010_create_users.sql
/// 0011_create_settings.sql
/// 0012_create_tags.sql
/// 0013_create_comments.sql
/// 0014_create_attachments.sql
/// 0015_create_activity_events.sql
/// 0016_create_audit_events.sql
/// 0017_create_domain_events.sql
/// 0018_create_sync_operations.sql
/// 0019_create_outbox.sql
/// 0020_create_inbox.sql

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrations_exist() {
        // This test will fail if migrations directory doesn't exist
        // or if migrations are not properly configured
        let _migrator = get_migrations();
    }
}