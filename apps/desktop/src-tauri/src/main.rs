//! KoreOS Desktop Application Entry Point
//!
//! This is the main entry point for the Tauri 2 desktop application.
//! It initializes the application state, sets up the database connection,
//! registers Tauri commands, and starts the event loop.

use std::sync::Arc;

use koreos_application::ApplicationState;
use koreos_common::config::AppConfig;
use koreos_infrastructure::database::DatabasePool;
use koreos_storage::repositories::RepositoryRegistry;
use tauri::{Manager, State};
use tauri_plugin_log::{Target, TargetKind};
use tracing::{error, info, Level};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod commands;
mod state;

use commands::*;
use state::AppState;

/// Main application entry point
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing subscriber
    init_tracing();

    info!("Starting KoreOS Desktop Application");

    // Load application configuration
    let config = AppConfig::load().unwrap_or_else(|e| {
        error!("Failed to load configuration: {}. Using defaults.", e);
        AppConfig::default()
    });

    // Build Tauri application
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default()
            .targets([
                Target::new(TargetKind::Stdout),
                Target::new(TargetKind::Webview),
                Target::new(TargetKind::LogDir { file_name: Some("koreos.log".to_string()) }),
            ])
            .level(Level::INFO)
            .build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_sql::Builder::default()
            .add_migrations("sqlite:koreos.db", koreos_storage::migrations::get_migrations())
            .build())
        .setup(|app| {
            // Initialize application state
            let app_handle = app.handle().clone();

            // Get database pool from SQL plugin
            let db_pool = app_handle.state::<tauri_plugin_sql::SqlitePool>().inner().clone();
            let database = DatabasePool::from_sqlite_pool(db_pool);

            // Initialize repository registry
            let repositories = RepositoryRegistry::new(database.clone());

            // Initialize application state
            let app_state = ApplicationState::new(
                config.clone(),
                database,
                repositories,
            );

            // Store in Tauri state
            app.manage(AppState {
                inner: Arc::new(app_state),
            });

            // Initialize system tray (if enabled)
            #[cfg(desktop)]
            {
                use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder};
                let quit_item = MenuItem::with_id(app, "quit", "Quit KoreOS", true, None::<&str>)?;
                let show_item = MenuItem::with_id(app, "show", "Show KoreOS", true, None::<&str>)?;
                let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

                TrayIconBuilder::new()
                    .icon(app.default_window_icon().cloned().unwrap())
                    .menu(&menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        _ => {}
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Workspace commands
            workspace::create_workspace,
            workspace::get_workspace,
            workspace::list_workspaces,
            workspace::update_workspace,
            workspace::delete_workspace,
            workspace::switch_workspace,
            // Project commands
            project::create_project,
            project::get_project,
            project::list_projects,
            project::update_project,
            project::delete_project,
            // Task commands
            task::create_task,
            task::get_task,
            task::list_tasks,
            task::update_task,
            task::delete_task,
            task::bulk_update_tasks,
            task::get_task_stats,
            // Knowledge commands
            knowledge::create_collection,
            knowledge::get_collection,
            knowledge::list_collections,
            knowledge::update_collection,
            knowledge::delete_collection,
            knowledge::create_item,
            knowledge::get_item,
            knowledge::list_items,
            knowledge::update_item,
            knowledge::delete_item,
            knowledge::search_items,
            // Document commands
            document::create_document,
            document::get_document,
            document::list_documents,
            document::update_document,
            document::delete_document,
            document::search_documents,
            // Search commands
            search::global_search,
            search::search_suggestions,
            // Settings commands
            settings::get_settings,
            settings::update_settings,
            settings::export_data,
            settings::import_data,
            // Health/Info commands
            health::health_check,
            health::get_app_info,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running KoreOS application");
}

/// Initialize tracing subscriber with appropriate configuration
fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("koreos=debug,tauri=info,sqlx=warn"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer()
            .with_target(true)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true)
            .with_ansi(false))
        .init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_config_default() {
        let config = AppConfig::default();
        assert!(!config.database_path.is_empty());
    }
}