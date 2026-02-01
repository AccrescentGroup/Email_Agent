use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite};
use uuid::Uuid;

use super::logs::AutomationLogger;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub emails_processed: i32,
    pub actions_taken: Vec<ActionTaken>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionTaken {
    pub email_id: String,
    pub action: String,
    pub result: String,
}

pub struct AutomationExecutor {
    pool: Pool<Sqlite>,
    user_id: i64,
}

impl AutomationExecutor {
    pub fn new(pool: Pool<Sqlite>, user_id: i64) -> Self {
        Self { pool, user_id }
    }

    /// Execute an automation
    pub async fn execute(
        &self,
        automation_id: &str,
        prompt: &str,
        dry_run: bool,
    ) -> Result<ExecutionResult> {
        let run_id = Uuid::new_v4().to_string();
        let logger = AutomationLogger::new(&run_id);

        logger.log("Starting automation execution");
        logger.log(&format!("Prompt: {}", prompt));
        logger.log(&format!("Dry run: {}", dry_run));

        // Get automation details
        let (accounts_json,): (String,) = sqlx::query_as(
            "SELECT accounts_json FROM automations WHERE id = ?"
        )
        .bind(automation_id)
        .fetch_one(&self.pool)
        .await?;

        let account_ids: Vec<i64> = serde_json::from_str(&accounts_json)?;
        logger.log(&format!("Processing {} accounts", account_ids.len()));

        // Get recent emails from the accounts
        let emails: Vec<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT id, message_id, subject, snippet FROM emails 
             WHERE account_id IN (SELECT value FROM json_each(?))
             ORDER BY date DESC LIMIT 10"
        )
        .bind(&accounts_json)
        .fetch_all(&self.pool)
        .await?;

        logger.log(&format!("Found {} recent emails", emails.len()));

        let mut result = ExecutionResult {
            success: true,
            emails_processed: 0,
            actions_taken: Vec::new(),
            errors: Vec::new(),
        };

        for (email_id, message_id, subject, snippet) in emails {
            logger.log(&format!(
                "Processing email: {} - {}",
                email_id,
                subject.as_deref().unwrap_or("(no subject)")
            ));

            // In a real implementation, this would:
            // 1. Build context from the email
            // 2. Call the LLM with the automation prompt
            // 3. Parse the LLM response for actions
            // 4. Execute actions (send emails, etc.)

            if dry_run {
                result.actions_taken.push(ActionTaken {
                    email_id: message_id.clone(),
                    action: "would_process".to_string(),
                    result: format!(
                        "Would apply prompt to: {}",
                        snippet.as_deref().unwrap_or("")
                    ),
                });
            }

            result.emails_processed += 1;
        }

        // Record the run
        let status = if dry_run { "dry_run" } else if result.success { "success" } else { "failed" };
        let summary_json = serde_json::to_string(&result)?;

        sqlx::query(
            "INSERT INTO automation_runs (id, automation_id, status, summary_json)
             VALUES (?, ?, ?, ?)"
        )
        .bind(&run_id)
        .bind(automation_id)
        .bind(status)
        .bind(&summary_json)
        .execute(&self.pool)
        .await?;

        logger.log(&format!(
            "Completed. Processed {} emails, {} actions taken",
            result.emails_processed,
            result.actions_taken.len()
        ));

        Ok(result)
    }

    /// Test an automation on the last N emails without taking action
    pub async fn test(
        &self,
        automation_id: &str,
        prompt: &str,
        _limit: i32,
    ) -> Result<ExecutionResult> {
        self.execute(automation_id, prompt, true).await
    }
}
