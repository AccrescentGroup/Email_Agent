use crate::db::models::Citation;
use crate::indexer::Embedder;
use crate::vector::VectorStore;
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub account_ids: Vec<i64>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResultItem {
    pub message_id: String,
    pub subject: String,
    pub date: i64,
    pub snippet: String,
    pub score: f32,
    pub account_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub results: Vec<SearchResultItem>,
    pub citations: Vec<Citation>,
    pub context: String,
}

#[tauri::command]
pub async fn search_emails(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> Result<SearchResponse, String> {
    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    // Generate query embedding
    let embedder = Embedder::default();
    
    if !embedder.is_available().await {
        return Err("Embedding model not available".to_string());
    }

    let query_embedding = embedder
        .embed(&query.query)
        .await
        .map_err(|e| e.to_string())?;

    // Search vector store
    let vectors_path = state.storage.user_vectors_path(user_id);
    let vector_store = VectorStore::new(&vectors_path).map_err(|e| e.to_string())?;

    let limit = query.limit.unwrap_or(5);
    let results = vector_store
        .search(&query_embedding, &query.account_ids, limit)
        .await
        .map_err(|e| e.to_string())?;

    // Build response
    let mut search_results = Vec::new();
    let mut citations = Vec::new();
    let mut context_parts = Vec::new();

    for (idx, result) in results.iter().enumerate() {
        search_results.push(SearchResultItem {
            message_id: result.message_id.clone(),
            subject: result.subject.clone(),
            date: result.date,
            snippet: truncate_text(&result.text, 200),
            score: result.score,
            account_id: result.account_id,
        });

        citations.push(Citation {
            id: result.id.clone(),
            subject: result.subject.clone(),
            date: result.date,
            snippet: truncate_text(&result.text, 100),
            message_id: result.message_id.clone(),
        });

        // Build context for RAG
        context_parts.push(format!(
            "[{}] Subject: {}\nDate: {}\nContent: {}\n",
            idx + 1,
            result.subject,
            format_date(result.date),
            result.text
        ));
    }

    Ok(SearchResponse {
        results: search_results,
        citations,
        context: context_parts.join("\n---\n"),
    })
}

#[tauri::command]
pub async fn get_email_context(
    state: State<'_, AppState>,
    message_id: String,
) -> Result<String, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    // Get email details
    let email: Option<(Option<String>, Option<String>, Option<String>, i64, Option<String>)> = 
        sqlx::query_as(
            "SELECT subject, from_address, body_path, date, snippet FROM emails WHERE message_id = ?"
        )
        .bind(&message_id)
        .fetch_optional(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    let (subject, from, body_path, date, snippet) = email.ok_or("Email not found")?;

    let body = if let Some(path) = body_path {
        std::fs::read_to_string(&path).unwrap_or_else(|_| snippet.unwrap_or_default())
    } else {
        snippet.unwrap_or_default()
    };

    Ok(format!(
        "Subject: {}\nFrom: {}\nDate: {}\n\n{}",
        subject.unwrap_or_default(),
        from.unwrap_or_default(),
        format_date(date),
        body
    ))
}

fn truncate_text(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}...", &text[..max_len.saturating_sub(3)])
    }
}

fn format_date(timestamp: i64) -> String {
    use chrono::{TimeZone, Utc};
    Utc.timestamp_opt(timestamp, 0)
        .single()
        .map(|dt| dt.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "Unknown date".to_string())
}
