use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub password_hash: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            created_at: user.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Account {
    pub id: i64,
    pub user_id: i64,
    pub provider: String,
    pub email_address: String,
    pub auth_ref: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountResponse {
    pub id: i64,
    pub email: String,
    pub provider: String,
    pub status: String,
    pub last_sync: Option<i64>,
    pub email_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Signature {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub content: String,
    pub is_default: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Chat {
    pub id: String,
    pub user_id: i64,
    pub title: Option<String>,
    pub default_model: String,
    pub require_send_approval: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub user_id: i64,
    pub title: Option<String>,
    pub default_model: String,
    pub require_send_approval: bool,
    pub account_ids: Vec<i64>,
    pub signature_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ChatMessage {
    pub id: String,
    pub chat_id: String,
    pub role: String,
    pub content: String,
    pub model_used: Option<String>,
    pub citations_json: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageResponse {
    pub id: String,
    pub chat_id: String,
    pub role: String,
    pub content: String,
    pub model_used: Option<String>,
    pub citations: Vec<Citation>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub id: String,
    pub subject: String,
    pub date: i64,
    pub snippet: String,
    pub message_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Email {
    pub id: i64,
    pub user_id: i64,
    pub account_id: i64,
    pub message_id: String,
    pub thread_id: Option<String>,
    pub subject: Option<String>,
    pub from_address: Option<String>,
    pub to_addresses: Option<String>,
    pub cc_addresses: Option<String>,
    pub bcc_addresses: Option<String>,
    pub date: i64,
    pub snippet: Option<String>,
    pub body_path: Option<String>,
    pub labels_json: Option<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Automation {
    pub id: String,
    pub user_id: i64,
    pub name: String,
    pub enabled: i64,
    pub schedule_cron: Option<String>,
    pub accounts_json: String,
    pub prompt: String,
    pub examples_json: Option<String>,
    pub require_send_approval: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationResponse {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub schedule: Option<String>,
    pub prompt: String,
    pub last_run: Option<i64>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AutomationRun {
    pub id: String,
    pub automation_id: String,
    pub ran_at: i64,
    pub status: String,
    pub summary_json: Option<String>,
    pub logs_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StyleMemory {
    pub id: i64,
    pub user_id: i64,
    pub scope: String,
    pub chat_id: Option<String>,
    pub memory_json: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SyncState {
    pub account_id: i64,
    pub last_history_id: Option<String>,
    pub last_sync_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub size: String,
    pub downloaded: bool,
}
