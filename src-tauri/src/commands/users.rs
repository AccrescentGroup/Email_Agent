use crate::db::models::UserResponse;
use crate::db::Database;
use crate::utils::crypto::{hash_password, verify_password};
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: i64,
    pub name: String,
}

#[tauri::command]
pub async fn list_users(state: State<'_, AppState>) -> Result<Vec<UserInfo>, String> {
    // Use global database to list users
    let global_db_path = state.storage.global_db_path();
    
    let db = Database::new(&global_db_path)
        .await
        .map_err(|e| e.to_string())?;

    let users: Vec<(i64, String)> = sqlx::query_as("SELECT id, name FROM users")
        .fetch_all(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(users
        .into_iter()
        .map(|(id, name)| UserInfo { id, name })
        .collect())
}

#[tauri::command]
pub async fn create_user(
    state: State<'_, AppState>,
    name: String,
    password: String,
) -> Result<UserResponse, String> {
    if name.trim().is_empty() {
        return Err("Username cannot be empty".to_string());
    }

    if password.len() < 6 {
        return Err("Password must be at least 6 characters".to_string());
    }

    // Use global database
    let global_db_path = state.storage.global_db_path();
    let db = Database::new(&global_db_path)
        .await
        .map_err(|e| e.to_string())?;

    // Check if user already exists
    let existing: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE name = ?")
        .bind(&name)
        .fetch_optional(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    if existing.is_some() {
        return Err("Username already exists".to_string());
    }

    // Hash password
    let password_hash = hash_password(&password).map_err(|e| e.to_string())?;

    // Create user
    let result = sqlx::query(
        "INSERT INTO users (name, password_hash) VALUES (?, ?) RETURNING id, name, password_hash, created_at",
    )
    .bind(&name)
    .bind(&password_hash)
    .fetch_one(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let id: i64 = sqlx::Row::get(&result, "id");
    let created_at: i64 = sqlx::Row::get(&result, "created_at");

    // Create user directories
    state
        .storage
        .create_user_directories(id)
        .map_err(|e| e.to_string())?;

    // Initialize user's database
    let user_db_path = state.storage.user_db_path(id);
    let _user_db = Database::new(&user_db_path)
        .await
        .map_err(|e| e.to_string())?;

    Ok(UserResponse {
        id,
        name,
        created_at,
    })
}

#[tauri::command]
pub async fn login(
    state: State<'_, AppState>,
    name: String,
    password: String,
) -> Result<UserResponse, String> {
    // Use global database
    let global_db_path = state.storage.global_db_path();
    let db = Database::new(&global_db_path)
        .await
        .map_err(|e| e.to_string())?;

    // Find user
    let user: Option<(i64, String, String, i64)> = sqlx::query_as(
        "SELECT id, name, password_hash, created_at FROM users WHERE name = ?",
    )
    .bind(&name)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let (id, name, password_hash, created_at) = user.ok_or("Invalid username or password")?;

    // Verify password
    let is_valid = verify_password(&password, &password_hash).map_err(|e| e.to_string())?;

    if !is_valid {
        return Err("Invalid username or password".to_string());
    }

    // Open user's database
    let user_db_path = state.storage.user_db_path(id);
    let user_db = Database::new(&user_db_path)
        .await
        .map_err(|e| e.to_string())?;

    // Store in app state
    let mut db_lock = state.db.lock().await;
    *db_lock = Some(user_db);

    let mut user_id_lock = state.current_user_id.lock().await;
    *user_id_lock = Some(id);

    Ok(UserResponse {
        id,
        name,
        created_at,
    })
}

#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    let mut db_lock = state.db.lock().await;
    *db_lock = None;

    let mut user_id_lock = state.current_user_id.lock().await;
    *user_id_lock = None;

    Ok(())
}

#[tauri::command]
pub async fn get_current_user(state: State<'_, AppState>) -> Result<Option<UserResponse>, String> {
    let user_id_lock = state.current_user_id.lock().await;
    
    match *user_id_lock {
        Some(id) => {
            let global_db_path = state.storage.global_db_path();
            let db = Database::new(&global_db_path)
                .await
                .map_err(|e| e.to_string())?;

            let user: Option<(i64, String, i64)> = sqlx::query_as(
                "SELECT id, name, created_at FROM users WHERE id = ?",
            )
            .bind(id)
            .fetch_optional(db.pool())
            .await
            .map_err(|e| e.to_string())?;

            Ok(user.map(|(id, name, created_at)| UserResponse {
                id,
                name,
                created_at,
            }))
        }
        None => Ok(None),
    }
}
