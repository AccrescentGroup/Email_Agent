use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite};

/// Style preferences learned from user feedback
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StylePreferences {
    pub tone: Option<String>,        // "formal", "casual", "professional"
    pub length: Option<String>,      // "concise", "detailed", "brief"
    pub format: Option<String>,      // "bullet_points", "paragraphs"
    pub directness: Option<String>,  // "direct", "diplomatic"
}

/// Feedback history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackEntry {
    pub message_id: String,
    pub feedback: String,  // "positive", "negative", "more_direct", etc.
    pub timestamp: i64,
}

/// Full style memory for a user or chat
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StyleMemoryData {
    pub preferences: StylePreferences,
    pub feedback_history: Vec<FeedbackEntry>,
}

pub struct StyleMemory;

impl StyleMemory {
    /// Get style memory for a user (global preferences)
    pub async fn get_user_memory(pool: &Pool<Sqlite>, user_id: i64) -> Result<StyleMemoryData> {
        let result: Option<(String,)> = sqlx::query_as(
            "SELECT memory_json FROM style_memory WHERE user_id = ? AND scope = 'user'"
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        match result {
            Some((json,)) => Ok(serde_json::from_str(&json)?),
            None => Ok(StyleMemoryData::default()),
        }
    }

    /// Get style memory for a specific chat
    pub async fn get_chat_memory(pool: &Pool<Sqlite>, chat_id: &str) -> Result<StyleMemoryData> {
        let result: Option<(String,)> = sqlx::query_as(
            "SELECT memory_json FROM style_memory WHERE chat_id = ? AND scope = 'chat'"
        )
        .bind(chat_id)
        .fetch_optional(pool)
        .await?;

        match result {
            Some((json,)) => Ok(serde_json::from_str(&json)?),
            None => Ok(StyleMemoryData::default()),
        }
    }

    /// Save feedback and update preferences
    pub async fn record_feedback(
        pool: &Pool<Sqlite>,
        user_id: i64,
        chat_id: Option<&str>,
        message_id: &str,
        feedback: &str,
    ) -> Result<()> {
        let scope = if chat_id.is_some() { "chat" } else { "user" };
        
        // Get existing memory
        let mut memory = if let Some(cid) = chat_id {
            Self::get_chat_memory(pool, cid).await?
        } else {
            Self::get_user_memory(pool, user_id).await?
        };

        // Add feedback to history
        memory.feedback_history.push(FeedbackEntry {
            message_id: message_id.to_string(),
            feedback: feedback.to_string(),
            timestamp: chrono::Utc::now().timestamp(),
        });

        // Keep only last 100 feedback entries
        if memory.feedback_history.len() > 100 {
            memory.feedback_history = memory.feedback_history
                .into_iter()
                .rev()
                .take(100)
                .collect();
            memory.feedback_history.reverse();
        }

        // Update preferences based on feedback
        Self::update_preferences_from_feedback(&mut memory.preferences, feedback);

        // Save memory
        let memory_json = serde_json::to_string(&memory)?;
        let now = chrono::Utc::now().timestamp();

        sqlx::query(
            "INSERT INTO style_memory (user_id, scope, chat_id, memory_json, updated_at)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT(user_id, scope, chat_id) 
             DO UPDATE SET memory_json = ?, updated_at = ?"
        )
        .bind(user_id)
        .bind(scope)
        .bind(chat_id)
        .bind(&memory_json)
        .bind(now)
        .bind(&memory_json)
        .bind(now)
        .execute(pool)
        .await?;

        Ok(())
    }

    /// Update preferences based on feedback
    fn update_preferences_from_feedback(prefs: &mut StylePreferences, feedback: &str) {
        match feedback {
            "more_direct" => prefs.directness = Some("direct".to_string()),
            "more_diplomatic" => prefs.directness = Some("diplomatic".to_string()),
            "shorter" => prefs.length = Some("concise".to_string()),
            "more_detailed" => prefs.length = Some("detailed".to_string()),
            "more_formal" => prefs.tone = Some("formal".to_string()),
            "more_casual" => prefs.tone = Some("casual".to_string()),
            _ => {}
        }
    }

    /// Generate style instructions for the LLM
    pub fn generate_style_prompt(memory: &StyleMemoryData) -> String {
        let mut instructions = Vec::new();

        if let Some(tone) = &memory.preferences.tone {
            instructions.push(format!("Use a {} tone.", tone));
        }

        if let Some(length) = &memory.preferences.length {
            instructions.push(format!("Keep responses {}.", length));
        }

        if let Some(directness) = &memory.preferences.directness {
            instructions.push(format!("Be {} in your communication.", directness));
        }

        if let Some(format) = &memory.preferences.format {
            instructions.push(format!("Format responses using {}.", format.replace('_', " ")));
        }

        // Add recent feedback context
        let recent_feedback: Vec<_> = memory
            .feedback_history
            .iter()
            .rev()
            .take(5)
            .collect();

        if !recent_feedback.is_empty() {
            let feedback_summary: Vec<_> = recent_feedback
                .iter()
                .map(|f| f.feedback.as_str())
                .collect();
            instructions.push(format!(
                "Recent user preferences: {}.",
                feedback_summary.join(", ")
            ));
        }

        if instructions.is_empty() {
            String::new()
        } else {
            format!("\nUser style preferences:\n{}", instructions.join("\n"))
        }
    }
}
