use crate::db::models::AutomationResponse;
use crate::AppState;
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAutomationInput {
    pub name: String,
    pub schedule: Option<String>,
    pub accounts: Vec<i64>,
    pub prompt: String,
    pub examples: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateAutomationInput {
    pub name: Option<String>,
    pub enabled: Option<bool>,
    pub schedule: Option<String>,
    pub accounts: Option<Vec<i64>>,
    pub prompt: Option<String>,
    pub require_send_approval: Option<bool>,
}

#[tauri::command]
pub async fn list_automations(
    state: State<'_, AppState>,
) -> Result<Vec<AutomationResponse>, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let automations: Vec<(String, String, i64, Option<String>, String)> = sqlx::query_as(
        "SELECT id, name, enabled, schedule_cron, prompt 
         FROM automations WHERE user_id = ? ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for (id, name, enabled, schedule, prompt) in automations {
        // Get last run
        let last_run: Option<(i64,)> = sqlx::query_as(
            "SELECT ran_at FROM automation_runs WHERE automation_id = ? ORDER BY ran_at DESC LIMIT 1",
        )
        .bind(&id)
        .fetch_optional(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        result.push(AutomationResponse {
            id,
            name,
            enabled: enabled != 0,
            schedule,
            prompt,
            last_run: last_run.map(|(ts,)| ts),
            status: "idle".to_string(),
        });
    }

    Ok(result)
}

#[tauri::command]
pub async fn create_automation(
    state: State<'_, AppState>,
    input: CreateAutomationInput,
) -> Result<AutomationResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let automation_id = Uuid::new_v4().to_string();
    let accounts_json = serde_json::to_string(&input.accounts).map_err(|e| e.to_string())?;
    let examples_json = input
        .examples
        .map(|e| serde_json::to_string(&e).unwrap_or_default());

    sqlx::query(
        "INSERT INTO automations (id, user_id, name, schedule_cron, accounts_json, prompt, examples_json) 
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&automation_id)
    .bind(user_id)
    .bind(&input.name)
    .bind(&input.schedule)
    .bind(&accounts_json)
    .bind(&input.prompt)
    .bind(&examples_json)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    Ok(AutomationResponse {
        id: automation_id,
        name: input.name,
        enabled: true,
        schedule: input.schedule,
        prompt: input.prompt,
        last_run: None,
        status: "idle".to_string(),
    })
}

#[tauri::command]
pub async fn update_automation(
    state: State<'_, AppState>,
    automation_id: String,
    input: UpdateAutomationInput,
) -> Result<AutomationResponse, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    // Build update query
    let mut updates = Vec::new();
    
    if input.name.is_some() {
        updates.push("name = ?");
    }
    if input.enabled.is_some() {
        updates.push("enabled = ?");
    }
    if input.schedule.is_some() {
        updates.push("schedule_cron = ?");
    }
    if input.accounts.is_some() {
        updates.push("accounts_json = ?");
    }
    if input.prompt.is_some() {
        updates.push("prompt = ?");
    }
    if input.require_send_approval.is_some() {
        updates.push("require_send_approval = ?");
    }

    if !updates.is_empty() {
        let query = format!(
            "UPDATE automations SET {} WHERE id = ?",
            updates.join(", ")
        );
        
        let mut q = sqlx::query(&query);
        
        if let Some(name) = &input.name {
            q = q.bind(name);
        }
        if let Some(enabled) = input.enabled {
            q = q.bind(if enabled { 1 } else { 0 });
        }
        if let Some(schedule) = &input.schedule {
            q = q.bind(schedule);
        }
        if let Some(accounts) = &input.accounts {
            let json = serde_json::to_string(accounts).map_err(|e| e.to_string())?;
            q = q.bind(json);
        }
        if let Some(prompt) = &input.prompt {
            q = q.bind(prompt);
        }
        if let Some(approval) = input.require_send_approval {
            q = q.bind(if approval { 1 } else { 0 });
        }
        
        q.bind(&automation_id)
            .execute(db.pool())
            .await
            .map_err(|e| e.to_string())?;
    }

    // Fetch updated automation
    let (id, name, enabled, schedule, prompt): (String, String, i64, Option<String>, String) =
        sqlx::query_as(
            "SELECT id, name, enabled, schedule_cron, prompt FROM automations WHERE id = ?",
        )
        .bind(&automation_id)
        .fetch_one(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    // Get last run
    let last_run: Option<(i64,)> = sqlx::query_as(
        "SELECT ran_at FROM automation_runs WHERE automation_id = ? ORDER BY ran_at DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_optional(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    Ok(AutomationResponse {
        id,
        name,
        enabled: enabled != 0,
        schedule,
        prompt,
        last_run: last_run.map(|(ts,)| ts),
        status: "idle".to_string(),
    })
}

#[tauri::command]
pub async fn delete_automation(
    state: State<'_, AppState>,
    automation_id: String,
) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    sqlx::query("DELETE FROM automations WHERE id = ?")
        .bind(&automation_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn run_automation(
    state: State<'_, AppState>,
    automation_id: String,
    dry_run: bool,
) -> Result<String, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    // Get automation
    let (_id, _name, _prompt): (String, String, String) = sqlx::query_as(
        "SELECT id, name, prompt FROM automations WHERE id = ?",
    )
    .bind(&automation_id)
    .fetch_one(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // Create run record
    let run_id = Uuid::new_v4().to_string();
    let status = if dry_run { "dry_run" } else { "running" };

    sqlx::query(
        "INSERT INTO automation_runs (id, automation_id, status) VALUES (?, ?, ?)",
    )
    .bind(&run_id)
    .bind(&automation_id)
    .bind(status)
    .execute(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    // TODO: Implement actual automation execution
    // For now, just mark as complete
    sqlx::query("UPDATE automation_runs SET status = ? WHERE id = ?")
        .bind(if dry_run { "dry_run" } else { "success" })
        .bind(&run_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(run_id)
}
