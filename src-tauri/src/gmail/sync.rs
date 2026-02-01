use super::api::{GmailClient, Message, get_body_text, get_header};
use anyhow::Result;
use sqlx::{Pool, Sqlite};
use std::path::Path;

pub struct EmailSyncer {
    client: GmailClient,
    user_id: i64,
    account_id: i64,
}

impl EmailSyncer {
    pub fn new(client: GmailClient, user_id: i64, account_id: i64) -> Self {
        Self {
            client,
            user_id,
            account_id,
        }
    }

    /// Perform initial sync - fetch all emails
    pub async fn initial_sync(&self, pool: &Pool<Sqlite>, email_dir: &Path) -> Result<()> {
        tracing::info!("Starting initial sync for account {}", self.account_id);

        let mut page_token: Option<String> = None;
        let mut total_synced = 0;

        loop {
            let response = self
                .client
                .list_messages(100, page_token.as_deref(), None)
                .await?;

            if let Some(messages) = response.messages {
                for msg_ref in messages {
                    match self.sync_message(&msg_ref.id, pool, email_dir).await {
                        Ok(_) => total_synced += 1,
                        Err(e) => {
                            tracing::error!("Failed to sync message {}: {}", msg_ref.id, e);
                        }
                    }
                }
            }

            page_token = response.next_page_token;
            if page_token.is_none() {
                break;
            }

            tracing::info!("Synced {} messages so far", total_synced);
        }

        // Update sync state
        let profile = self.client.get_profile().await?;
        if let Some(history_id) = profile.history_id {
            sqlx::query(
                "INSERT INTO sync_state (account_id, last_history_id, last_sync_at) 
                 VALUES (?, ?, strftime('%s', 'now'))
                 ON CONFLICT(account_id) DO UPDATE SET 
                 last_history_id = ?, last_sync_at = strftime('%s', 'now')"
            )
            .bind(self.account_id)
            .bind(&history_id)
            .bind(&history_id)
            .execute(pool)
            .await?;
        }

        tracing::info!("Initial sync complete. Synced {} messages", total_synced);
        Ok(())
    }

    /// Perform incremental sync using Gmail History API
    pub async fn incremental_sync(&self, pool: &Pool<Sqlite>, email_dir: &Path) -> Result<()> {
        // Get last history ID
        let sync_state: Option<(Option<String>,)> = sqlx::query_as(
            "SELECT last_history_id FROM sync_state WHERE account_id = ?"
        )
        .bind(self.account_id)
        .fetch_optional(pool)
        .await?;

        let last_history_id = match sync_state {
            Some((Some(id),)) => id,
            _ => {
                // No history ID, need full sync
                return self.initial_sync(pool, email_dir).await;
            }
        };

        tracing::info!("Starting incremental sync from history {}", last_history_id);

        let mut page_token: Option<String> = None;
        let mut new_message_ids = Vec::new();
        let mut deleted_message_ids = Vec::new();
        let mut latest_history_id = last_history_id.clone();

        loop {
            let response = self
                .client
                .list_history(&last_history_id, page_token.as_deref())
                .await?;

            if let Some(history_id) = response.history_id {
                latest_history_id = history_id;
            }

            if let Some(history) = response.history {
                for h in history {
                    if let Some(added) = h.messages_added {
                        for m in added {
                            new_message_ids.push(m.message.id);
                        }
                    }
                    if let Some(deleted) = h.messages_deleted {
                        for m in deleted {
                            deleted_message_ids.push(m.message.id);
                        }
                    }
                }
            }

            page_token = response.next_page_token;
            if page_token.is_none() {
                break;
            }
        }

        // Sync new messages
        for msg_id in &new_message_ids {
            if let Err(e) = self.sync_message(msg_id, pool, email_dir).await {
                tracing::error!("Failed to sync message {}: {}", msg_id, e);
            }
        }

        // Remove deleted messages
        for msg_id in &deleted_message_ids {
            sqlx::query("DELETE FROM emails WHERE account_id = ? AND message_id = ?")
                .bind(self.account_id)
                .bind(msg_id)
                .execute(pool)
                .await?;
        }

        // Update sync state
        sqlx::query(
            "UPDATE sync_state SET last_history_id = ?, last_sync_at = strftime('%s', 'now') 
             WHERE account_id = ?"
        )
        .bind(&latest_history_id)
        .bind(self.account_id)
        .execute(pool)
        .await?;

        tracing::info!(
            "Incremental sync complete. Added {} messages, deleted {}",
            new_message_ids.len(),
            deleted_message_ids.len()
        );

        Ok(())
    }

    /// Sync a single message
    async fn sync_message(
        &self,
        message_id: &str,
        pool: &Pool<Sqlite>,
        email_dir: &Path,
    ) -> Result<()> {
        // Check if already synced
        let existing: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM emails WHERE account_id = ? AND message_id = ?"
        )
        .bind(self.account_id)
        .bind(message_id)
        .fetch_optional(pool)
        .await?;

        if existing.is_some() {
            return Ok(());
        }

        // Fetch full message
        let message = self.client.get_message(message_id).await?;

        // Extract metadata
        let subject = get_header(&message, "Subject");
        let from = get_header(&message, "From");
        let to = get_header(&message, "To");
        let cc = get_header(&message, "Cc");
        let date = message
            .internal_date
            .as_ref()
            .and_then(|d| d.parse::<i64>().ok())
            .map(|ms| ms / 1000)
            .unwrap_or_else(|| chrono::Utc::now().timestamp());

        let labels_json = message
            .label_ids
            .as_ref()
            .map(|l| serde_json::to_string(l).unwrap_or_default());

        // Insert email record
        let result = sqlx::query(
            "INSERT INTO emails (user_id, account_id, message_id, thread_id, subject, 
             from_address, to_addresses, cc_addresses, date, snippet, labels_json)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(self.user_id)
        .bind(self.account_id)
        .bind(message_id)
        .bind(&message.thread_id)
        .bind(&subject)
        .bind(&from)
        .bind(&to)
        .bind(&cc)
        .bind(date)
        .bind(&message.snippet)
        .bind(&labels_json)
        .execute(pool)
        .await?;

        let email_id = result.last_insert_rowid();

        // Save body text
        if let Some(body_text) = get_body_text(&message) {
            let email_path = email_dir.join(email_id.to_string());
            std::fs::create_dir_all(&email_path)?;

            let body_path = email_path.join("body.txt");
            std::fs::write(&body_path, &body_text)?;

            sqlx::query("UPDATE emails SET body_path = ? WHERE id = ?")
                .bind(body_path.to_string_lossy().to_string())
                .bind(email_id)
                .execute(pool)
                .await?;
        }

        // Process attachments
        self.sync_attachments(&message, email_id, pool, email_dir)
            .await?;

        Ok(())
    }

    /// Sync attachments for a message
    async fn sync_attachments(
        &self,
        message: &Message,
        email_id: i64,
        pool: &Pool<Sqlite>,
        email_dir: &Path,
    ) -> Result<()> {
        fn find_attachments(part: &super::api::MessagePart) -> Vec<(String, String, String)> {
            let mut attachments = Vec::new();

            if let Some(filename) = &part.filename {
                if !filename.is_empty() {
                    if let Some(body) = &part.body {
                        if let Some(attachment_id) = &body.attachment_id {
                            let mime_type = part.mime_type.clone().unwrap_or_default();
                            attachments.push((
                                attachment_id.clone(),
                                filename.clone(),
                                mime_type,
                            ));
                        }
                    }
                }
            }

            if let Some(parts) = &part.parts {
                for p in parts {
                    attachments.extend(find_attachments(p));
                }
            }

            attachments
        }

        if let Some(payload) = &message.payload {
            let attachments = find_attachments(payload);

            for (attachment_id, filename, mime_type) in attachments {
                // Download attachment
                match self
                    .client
                    .get_attachment(&message.id, &attachment_id)
                    .await
                {
                    Ok(attachment) => {
                        // Create attachments directory
                        let attachments_dir = email_dir.join(email_id.to_string()).join("attachments");
                        std::fs::create_dir_all(&attachments_dir)?;

                        // Save attachment
                        let file_path = attachments_dir.join(&filename);
                        
                        // Decode base64url
                        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
                        if let Ok(data) = URL_SAFE_NO_PAD.decode(&attachment.data) {
                            std::fs::write(&file_path, &data)?;

                            // Insert attachment record
                            sqlx::query(
                                "INSERT INTO attachments (email_id, filename, mime_type, file_path)
                                 VALUES (?, ?, ?, ?)"
                            )
                            .bind(email_id)
                            .bind(&filename)
                            .bind(&mime_type)
                            .bind(file_path.to_string_lossy().to_string())
                            .execute(pool)
                            .await?;
                        }
                    }
                    Err(e) => {
                        tracing::error!(
                            "Failed to download attachment {} for message {}: {}",
                            attachment_id,
                            message.id,
                            e
                        );
                    }
                }
            }
        }

        Ok(())
    }
}
