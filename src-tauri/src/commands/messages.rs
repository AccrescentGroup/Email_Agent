use crate::db::models::{Citation, MessageResponse};
use crate::models::OllamaProvider;
use crate::models::provider::{ChatMessage as ProviderChatMessage, LLMProvider};
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct SendMessageInput {
    pub content: String,
    pub model: Option<String>,
}

#[tauri::command]
pub async fn list_messages(
    state: State<'_, AppState>,
    chat_id: String,
) -> Result<Vec<MessageResponse>, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let messages: Vec<(String, String, String, String, Option<String>, Option<String>, i64)> =
        sqlx::query_as(
            "SELECT id, chat_id, role, content, model_used, citations_json, created_at 
             FROM chat_messages WHERE chat_id = ? ORDER BY created_at ASC",
        )
        .bind(&chat_id)
        .fetch_all(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(messages
        .into_iter()
        .map(|(id, chat_id, role, content, model_used, citations_json, created_at)| {
            let citations: Vec<Citation> = citations_json
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();

            MessageResponse {
                id,
                chat_id,
                role,
                content,
                model_used,
                citations,
                created_at,
            }
        })
        .collect())
}

#[tauri::command]
pub async fn send_message(
    state: State<'_, AppState>,
    chat_id: String,
    input: SendMessageInput,
) -> Result<MessageResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let now = chrono::Utc::now().timestamp();
    let user_msg_id = Uuid::new_v4().to_string();

    // Save user message
    sqlx::query(
        "INSERT INTO chat_messages (id, chat_id, role, content, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&user_msg_id)
    .bind(&chat_id)
    .bind("user")
    .bind(&input.content)
    .bind(now)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Get chat's default model
    let model: String = if let Some(m) = input.model {
        m
    } else {
        let (default_model,): (String,) = sqlx::query_as("SELECT default_model FROM chats WHERE id = ?")
            .bind(&chat_id)
            .fetch_one(db.pool())
            .await
            .map_err(|e| e.to_string())?;
        default_model
    };

    // Get conversation history
    let history: Vec<(String, String)> = sqlx::query_as(
        "SELECT role, content FROM chat_messages 
         WHERE chat_id = ? ORDER BY created_at ASC LIMIT 20",
    )
    .bind(&chat_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Build messages for LLM
    let mut messages: Vec<ProviderChatMessage> = vec![ProviderChatMessage {
        role: "system".to_string(),
        content: "You are MailAgent, an AI email assistant. You help users search their emails, draft responses, and manage their inbox. Be helpful, concise, and accurate. If you don't have information about specific emails, let the user know.".to_string(),
    }];

    for (role, content) in history {
        messages.push(ProviderChatMessage { role, content });
    }

    // Generate response
    let provider = OllamaProvider::default();
    
    let response = if provider.is_available().await {
        match provider.chat(messages, &model).await {
            Ok(resp) => resp.text,
            Err(e) => {
                tracing::error!("LLM error: {}", e);
                "I apologize, but I'm having trouble connecting to the AI model. Please make sure Ollama is running and try again.".to_string()
            }
        }
    } else {
        "I'm currently unable to connect to the AI model. Please make sure Ollama is running on your system. You can start it by running 'ollama serve' in your terminal.".to_string()
    };

    // Save assistant message
    let assistant_msg_id = Uuid::new_v4().to_string();
    let assistant_created_at = chrono::Utc::now().timestamp();

    sqlx::query(
        "INSERT INTO chat_messages (id, chat_id, role, content, model_used, created_at) 
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&assistant_msg_id)
    .bind(&chat_id)
    .bind("assistant")
    .bind(&response)
    .bind(&model)
    .bind(assistant_created_at)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Update chat title if this is the first message
    let msg_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM chat_messages WHERE chat_id = ?",
    )
    .bind(&chat_id)
    .fetch_one(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    if msg_count.0 <= 2 {
        let title: String = if input.content.len() > 50 {
            format!("{}...", &input.content[..50])
        } else {
            input.content.clone()
        };

        sqlx::query("UPDATE chats SET title = ?, updated_at = ? WHERE id = ? AND title IS NULL")
            .bind(&title)
            .bind(assistant_created_at)
            .bind(&chat_id)
            .execute(db.pool())
            .await
            .map_err(|e| e.to_string())?;
    }

    // Update chat's updated_at
    sqlx::query("UPDATE chats SET updated_at = ? WHERE id = ?")
        .bind(assistant_created_at)
        .bind(&chat_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(MessageResponse {
        id: assistant_msg_id,
        chat_id,
        role: "assistant".to_string(),
        content: response,
        model_used: Some(model),
        citations: vec![],
        created_at: assistant_created_at,
    })
}
