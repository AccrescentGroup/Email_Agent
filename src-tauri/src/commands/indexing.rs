use crate::indexer::{TextChunker, TextExtractor, Embedder};
use crate::vector::{VectorStore, EmailVector};
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct IndexingStatus {
    pub account_id: i64,
    pub total_emails: i64,
    pub indexed_emails: i64,
    pub status: String,
}

#[tauri::command]
pub async fn index_account(
    state: State<'_, AppState>,
    account_id: i64,
) -> Result<IndexingStatus, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    // Get emails that need indexing
    let emails: Vec<(i64, String, Option<String>, Option<String>, i64)> = sqlx::query_as(
        "SELECT id, message_id, subject, body_path, date FROM emails 
         WHERE account_id = ? ORDER BY date DESC"
    )
    .bind(account_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let total_emails = emails.len() as i64;
    let mut indexed_emails = 0i64;

    // Initialize vector store
    let vectors_path = state.storage.user_vectors_path(user_id);
    let vector_store = VectorStore::new(&vectors_path).map_err(|e| e.to_string())?;

    // Initialize embedder
    let embedder = Embedder::default();
    
    if !embedder.is_available().await {
        return Err("Embedding model not available. Please ensure Ollama is running and nomic-embed-text is installed.".to_string());
    }

    let chunker = TextChunker::default();

    for (email_id, message_id, subject, body_path, date) in emails {
        // Read body text
        let body_text = if let Some(path) = body_path {
            std::fs::read_to_string(&path).unwrap_or_default()
        } else {
            continue;
        };

        if body_text.is_empty() {
            continue;
        }

        // Chunk the text
        let chunks = chunker.chunk(&body_text);

        // Generate embeddings and store
        for chunk in chunks {
            match embedder.embed(&chunk.text).await {
                Ok(embedding) => {
                    let vector = EmailVector {
                        id: Uuid::new_v4().to_string(),
                        user_id,
                        account_id,
                        message_id: message_id.clone(),
                        source_type: "email_body".to_string(),
                        subject: subject.clone().unwrap_or_default(),
                        date,
                        chunk_id: chunk.id,
                        text: chunk.text,
                        embedding,
                    };

                    if let Err(e) = vector_store.insert(vec![vector]).await {
                        tracing::error!("Failed to insert vector: {}", e);
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to generate embedding: {}", e);
                }
            }
        }

        indexed_emails += 1;

        // Index attachments
        let attachments: Vec<(i64, String, Option<String>)> = sqlx::query_as(
            "SELECT id, file_path, extracted_text_path FROM attachments WHERE email_id = ?"
        )
        .bind(email_id)
        .fetch_all(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        for (_attachment_id, file_path, extracted_path) in attachments {
            // Try to extract text from attachment
            let attachment_text = if let Some(path) = extracted_path {
                std::fs::read_to_string(&path).ok()
            } else {
                TextExtractor::extract_file(std::path::Path::new(&file_path)).ok()
            };

            if let Some(text) = attachment_text {
                if !text.is_empty() {
                    let chunks = chunker.chunk(&text);
                    
                    for chunk in chunks {
                        if let Ok(embedding) = embedder.embed(&chunk.text).await {
                            let vector = EmailVector {
                                id: Uuid::new_v4().to_string(),
                                user_id,
                                account_id,
                                message_id: message_id.clone(),
                                source_type: "attachment".to_string(),
                                subject: subject.clone().unwrap_or_default(),
                                date,
                                chunk_id: chunk.id,
                                text: chunk.text,
                                embedding,
                            };

                            if let Err(e) = vector_store.insert(vec![vector]).await {
                                tracing::error!("Failed to insert attachment vector: {}", e);
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(IndexingStatus {
        account_id,
        total_emails,
        indexed_emails,
        status: "complete".to_string(),
    })
}

#[tauri::command]
pub async fn get_indexing_status(
    state: State<'_, AppState>,
    account_id: i64,
) -> Result<IndexingStatus, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let (total_emails,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM emails WHERE account_id = ?"
    )
    .bind(account_id)
    .fetch_one(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let vectors_path = state.storage.user_vectors_path(user_id);
    let vector_store = VectorStore::new(&vectors_path).map_err(|e| e.to_string())?;
    
    let indexed_count = vector_store.count().await.map_err(|e| e.to_string())? as i64;

    Ok(IndexingStatus {
        account_id,
        total_emails,
        indexed_emails: indexed_count,
        status: if indexed_count >= total_emails { "complete" } else { "pending" }.to_string(),
    })
}

#[tauri::command]
pub async fn reset_index(
    state: State<'_, AppState>,
    account_id: i64,
) -> Result<(), String> {
    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let vectors_path = state.storage.user_vectors_path(user_id);
    let vector_store = VectorStore::new(&vectors_path).map_err(|e| e.to_string())?;
    
    vector_store.delete_account(account_id).await.map_err(|e| e.to_string())?;

    Ok(())
}
