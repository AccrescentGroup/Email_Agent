use crate::db::models::ChatResponse;
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateChatInput {
    pub title: Option<String>,
    pub default_model: Option<String>,
    pub account_ids: Option<Vec<i64>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateChatInput {
    pub title: Option<String>,
    pub default_model: Option<String>,
    pub require_send_approval: Option<bool>,
    pub account_ids: Option<Vec<i64>>,
    pub signature_id: Option<i64>,
}

#[tauri::command]
pub async fn list_chats(state: State<'_, AppState>) -> Result<Vec<ChatResponse>, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let chats: Vec<(String, i64, Option<String>, String, i64, i64, i64)> = sqlx::query_as(
        "SELECT id, user_id, title, default_model, require_send_approval, created_at, updated_at 
         FROM chats WHERE user_id = ? ORDER BY updated_at DESC",
    )
    .bind(user_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for (id, user_id, title, default_model, require_send_approval, created_at, updated_at) in chats {
        // Get associated accounts
        let account_ids: Vec<(i64,)> = sqlx::query_as(
            "SELECT account_id FROM chat_accounts WHERE chat_id = ?",
        )
        .bind(&id)
        .fetch_all(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        // Get signature
        let signature: Option<(i64,)> = sqlx::query_as(
            "SELECT signature_id FROM chat_signatures WHERE chat_id = ? AND is_default = 1",
        )
        .bind(&id)
        .fetch_optional(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        result.push(ChatResponse {
            id,
            user_id,
            title,
            default_model,
            require_send_approval: require_send_approval != 0,
            account_ids: account_ids.into_iter().map(|(id,)| id).collect(),
            signature_id: signature.map(|(id,)| id),
            created_at,
            updated_at,
        });
    }

    Ok(result)
}

#[tauri::command]
pub async fn create_chat(
    state: State<'_, AppState>,
    input: CreateChatInput,
) -> Result<ChatResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let chat_id = Uuid::new_v4().to_string();
    let default_model = input.default_model.unwrap_or_else(|| "llama3.2:3b".to_string());
    let now = chrono::Utc::now().timestamp();

    sqlx::query(
        "INSERT INTO chats (id, user_id, title, default_model, created_at, updated_at) 
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&chat_id)
    .bind(user_id)
    .bind(&input.title)
    .bind(&default_model)
    .bind(now)
    .bind(now)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Associate accounts if provided
    if let Some(account_ids) = &input.account_ids {
        for account_id in account_ids {
            sqlx::query("INSERT INTO chat_accounts (chat_id, account_id) VALUES (?, ?)")
                .bind(&chat_id)
                .bind(account_id)
                .execute(db.pool())
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(ChatResponse {
        id: chat_id,
        user_id,
        title: input.title,
        default_model,
        require_send_approval: true,
        account_ids: input.account_ids.unwrap_or_default(),
        signature_id: None,
        created_at: now,
        updated_at: now,
    })
}

#[tauri::command]
pub async fn update_chat(
    state: State<'_, AppState>,
    chat_id: String,
    input: UpdateChatInput,
) -> Result<ChatResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let now = chrono::Utc::now().timestamp();

    // Build update query dynamically
    let mut updates = vec!["updated_at = ?".to_string()];
    let mut has_title = false;
    let mut has_model = false;
    let mut has_approval = false;

    if input.title.is_some() {
        updates.push("title = ?".to_string());
        has_title = true;
    }
    if input.default_model.is_some() {
        updates.push("default_model = ?".to_string());
        has_model = true;
    }
    if input.require_send_approval.is_some() {
        updates.push("require_send_approval = ?".to_string());
        has_approval = true;
    }

    let query = format!("UPDATE chats SET {} WHERE id = ?", updates.join(", "));
    let mut q = sqlx::query(&query).bind(now);

    if has_title {
        q = q.bind(&input.title);
    }
    if has_model {
        q = q.bind(&input.default_model);
    }
    if has_approval {
        q = q.bind(input.require_send_approval.map(|v| if v { 1 } else { 0 }));
    }

    q.bind(&chat_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    // Update accounts if provided
    if let Some(account_ids) = &input.account_ids {
        sqlx::query("DELETE FROM chat_accounts WHERE chat_id = ?")
            .bind(&chat_id)
            .execute(db.pool())
            .await
            .map_err(|e| e.to_string())?;

        for account_id in account_ids {
            sqlx::query("INSERT INTO chat_accounts (chat_id, account_id) VALUES (?, ?)")
                .bind(&chat_id)
                .bind(account_id)
                .execute(db.pool())
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    // Drop the lock before calling get_chat which needs to borrow state
    drop(db_lock);

    // Get updated chat
    get_chat(state, chat_id).await
}

#[tauri::command]
pub async fn delete_chat(state: State<'_, AppState>, chat_id: String) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    sqlx::query("DELETE FROM chats WHERE id = ?")
        .bind(&chat_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn get_chat(state: State<'_, AppState>, chat_id: String) -> Result<ChatResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let chat: (String, i64, Option<String>, String, i64, i64, i64) = sqlx::query_as(
        "SELECT id, user_id, title, default_model, require_send_approval, created_at, updated_at 
         FROM chats WHERE id = ?",
    )
    .bind(&chat_id)
    .fetch_one(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let (id, user_id, title, default_model, require_send_approval, created_at, updated_at) = chat;

    // Get associated accounts
    let account_ids: Vec<(i64,)> = sqlx::query_as(
        "SELECT account_id FROM chat_accounts WHERE chat_id = ?",
    )
    .bind(&chat_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Get signature
    let signature: Option<(i64,)> = sqlx::query_as(
        "SELECT signature_id FROM chat_signatures WHERE chat_id = ? AND is_default = 1",
    )
    .bind(&chat_id)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    Ok(ChatResponse {
        id,
        user_id,
        title,
        default_model,
        require_send_approval: require_send_approval != 0,
        account_ids: account_ids.into_iter().map(|(id,)| id).collect(),
        signature_id: signature.map(|(id,)| id),
        created_at,
        updated_at,
    })
}
