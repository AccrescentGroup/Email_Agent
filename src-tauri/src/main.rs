// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent;
mod automations;
mod commands;
mod db;
mod gmail;
mod indexer;
mod models;
mod storage;
mod utils;
mod vector;

use std::sync::Arc;
use tokio::sync::Mutex;

use db::Database;
use storage::AppStorage;

pub struct AppState {
    pub db: Arc<Mutex<Option<Database>>>,
    pub storage: AppStorage,
    pub current_user_id: Arc<Mutex<Option<i64>>>,
}

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    let storage = AppStorage::new().expect("Failed to initialize storage");

    let app_state = AppState {
        db: Arc::new(Mutex::new(None)),
        storage,
        current_user_id: Arc::new(Mutex::new(None)),
    };

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            // User commands
            commands::users::list_users,
            commands::users::create_user,
            commands::users::login,
            commands::users::logout,
            commands::users::get_current_user,
            
            // Chat commands
            commands::chats::list_chats,
            commands::chats::create_chat,
            commands::chats::update_chat,
            commands::chats::delete_chat,
            commands::chats::get_chat,
            
            // Message commands
            commands::messages::list_messages,
            commands::messages::send_message,
            
            // Account commands
            commands::accounts::list_accounts,
            commands::accounts::delete_account,
            commands::accounts::sync_account,
            commands::accounts::connect_gmail,
            
            // Model commands
            commands::models::list_models,
            commands::models::get_model_status,
            commands::models::download_model,
            
            // Automation commands
            commands::automations::list_automations,
            commands::automations::create_automation,
            commands::automations::update_automation,
            commands::automations::delete_automation,
            commands::automations::run_automation,
            
            // Settings commands
            commands::settings::get_settings,
            commands::settings::update_settings,
            
            // Indexing commands
            commands::indexing::index_account,
            commands::indexing::get_indexing_status,
            commands::indexing::reset_index,
            
            // Retrieval commands
            commands::retrieval::search_emails,
            commands::retrieval::get_email_context,
            
            // Memory commands
            commands::memory::record_feedback,
            commands::memory::get_user_style,
            commands::memory::get_chat_style,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
