use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct UserSettings {
    pub default_model: Option<String>,
    pub storage_path: Option<String>,
    pub auto_sync_interval: Option<i64>,
    pub notifications_enabled: Option<bool>,
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<UserSettings, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let settings: Option<(String,)> = sqlx::query_as(
        "SELECT settings_json FROM settings WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    match settings {
        Some((json,)) => {
            serde_json::from_str(&json).map_err(|e| e.to_string())
        }
        None => Ok(UserSettings::default()),
    }
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: UserSettings,
) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let settings_json = serde_json::to_string(&settings).map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().timestamp();

    sqlx::query(
        "INSERT INTO settings (user_id, settings_json, updated_at) VALUES (?, ?, ?)
         ON CONFLICT(user_id) DO UPDATE SET settings_json = ?, updated_at = ?",
    )
    .bind(user_id)
    .bind(&settings_json)
    .bind(now)
    .bind(&settings_json)
    .bind(now)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}
