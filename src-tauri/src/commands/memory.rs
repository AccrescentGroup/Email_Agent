use crate::agent::memory::{StyleMemory, StyleMemoryData};
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct FeedbackInput {
    pub message_id: String,
    pub feedback: String,
    pub chat_id: Option<String>,
}

#[tauri::command]
pub async fn record_feedback(
    state: State<'_, AppState>,
    input: FeedbackInput,
) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    StyleMemory::record_feedback(
        db.pool(),
        user_id,
        input.chat_id.as_deref(),
        &input.message_id,
        &input.feedback,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_user_style(
    state: State<'_, AppState>,
) -> Result<StyleMemoryData, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    StyleMemory::get_user_memory(db.pool(), user_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_chat_style(
    state: State<'_, AppState>,
    chat_id: String,
) -> Result<StyleMemoryData, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    StyleMemory::get_chat_memory(db.pool(), &chat_id)
        .await
        .map_err(|e| e.to_string())
}
