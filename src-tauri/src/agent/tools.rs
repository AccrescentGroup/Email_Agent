use crate::gmail::api::{GmailClient, encode_message_for_send};
use crate::indexer::Embedder;
use crate::vector::{VectorStore, SearchResult};
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Draft email structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailDraft {
    pub id: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body: String,
    pub signature: Option<String>,
    pub from_account_id: i64,
}

/// Result of a tool execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToolResult {
    SearchResults {
        results: Vec<SearchResult>,
        context: String,
    },
    DraftCreated {
        draft: EmailDraft,
    },
    EmailSent {
        message_id: String,
    },
    Error {
        message: String,
    },
}

pub struct AgentTools {
    embedder: Embedder,
}

impl AgentTools {
    pub fn new() -> Self {
        Self {
            embedder: Embedder::default(),
        }
    }

    /// Search emails using semantic search
    pub async fn search_emails(
        &self,
        query: &str,
        vector_store: &VectorStore,
        account_ids: &[i64],
        limit: usize,
    ) -> Result<ToolResult> {
        // Generate query embedding
        let query_embedding = self.embedder.embed(query).await?;

        // Search vector store
        let results = vector_store
            .search(&query_embedding, account_ids, limit)
            .await?;

        // Build context for LLM
        let context = results
            .iter()
            .enumerate()
            .map(|(idx, r)| {
                format!(
                    "[{}] Subject: {}\nDate: {}\nContent: {}\n",
                    idx + 1,
                    r.subject,
                    format_timestamp(r.date),
                    truncate(&r.text, 500)
                )
            })
            .collect::<Vec<_>>()
            .join("\n---\n");

        Ok(ToolResult::SearchResults { results, context })
    }

    /// Create an email draft
    pub async fn draft_email(
        &self,
        to: Vec<String>,
        subject: String,
        body: String,
        cc: Option<Vec<String>>,
        bcc: Option<Vec<String>>,
        signature: Option<String>,
        from_account_id: i64,
    ) -> Result<ToolResult> {
        let draft = EmailDraft {
            id: uuid::Uuid::new_v4().to_string(),
            to,
            cc: cc.unwrap_or_default(),
            bcc: bcc.unwrap_or_default(),
            subject,
            body,
            signature,
            from_account_id,
        };

        Ok(ToolResult::DraftCreated { draft })
    }

    /// Send an email via Gmail API
    pub async fn send_email(
        &self,
        draft: &EmailDraft,
        from_email: &str,
        gmail_client: &GmailClient,
    ) -> Result<ToolResult> {
        let mut body = draft.body.clone();
        if let Some(sig) = &draft.signature {
            body.push_str("\n\n");
            body.push_str(sig);
        }

        let to_str = draft.to.join(", ");
        let cc_str = if draft.cc.is_empty() { None } else { Some(draft.cc.join(", ")) };
        let bcc_str = if draft.bcc.is_empty() { None } else { Some(draft.bcc.join(", ")) };

        let raw_message = encode_message_for_send(
            from_email,
            &to_str,
            &draft.subject,
            &body,
            cc_str.as_deref(),
            bcc_str.as_deref(),
        );

        let response = gmail_client.send_message(&raw_message).await?;

        Ok(ToolResult::EmailSent {
            message_id: response.id,
        })
    }
}

fn format_timestamp(ts: i64) -> String {
    use chrono::{TimeZone, Utc};
    Utc.timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "Unknown date".to_string())
}

fn truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}...", &text[..max_len.saturating_sub(3)])
    }
}
