use crate::db::models::AccountResponse;
use crate::gmail::oauth::{GmailOAuth, default_oauth_config, OAuthConfig};
use crate::AppState;
use tauri::{State, Manager};
use serde::Deserialize;
use std::fs;

#[tauri::command]
pub async fn list_accounts(state: State<'_, AppState>) -> Result<Vec<AccountResponse>, String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    let user_id_lock = state.current_user_id.lock().await;
    let user_id = user_id_lock.ok_or("Not logged in")?;

    let accounts: Vec<(i64, String, String)> = sqlx::query_as(
        "SELECT id, email_address, provider FROM accounts WHERE user_id = ?",
    )
    .bind(user_id)
    .fetch_all(db.pool())
    .await
    .map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for (id, email, provider) in accounts {
        // Get sync state
        let sync_state: Option<(Option<String>, i64)> = sqlx::query_as(
            "SELECT last_history_id, last_sync_at FROM sync_state WHERE account_id = ?",
        )
        .bind(id)
        .fetch_optional(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        // Get email count
        let (email_count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM emails WHERE account_id = ?",
        )
        .bind(id)
        .fetch_one(db.pool())
        .await
        .map_err(|e| e.to_string())?;

        result.push(AccountResponse {
            id,
            email,
            provider,
            status: "connected".to_string(),
            last_sync: sync_state.map(|(_, ts)| ts),
            email_count,
        });
    }

    Ok(result)
}

#[tauri::command]
pub async fn delete_account(
    state: State<'_, AppState>,
    account_id: i64,
) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let db = db_lock.as_ref().ok_or("Not logged in")?;

    // Delete account (cascade will handle related tables)
    sqlx::query("DELETE FROM accounts WHERE id = ?")
        .bind(account_id)
        .execute(db.pool())
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn sync_account(
    state: State<'_, AppState>,
    account_id: i64,
) -> Result<(), String> {
    let db_lock = state.db.lock().await;
    let _db = db_lock.as_ref().ok_or("Not logged in")?;

    // TODO: Implement actual Gmail sync
    // For now, just update the sync timestamp
    tracing::info!("Syncing account {}", account_id);

    Ok(())
}

#[tauri::command]
pub async fn connect_gmail(state: State<'_, AppState>) -> Result<String, String> {
    // #region agent log
    let log_entry = serde_json::json!({
        "sessionId": "debug-session",
        "runId": "run1",
        "hypothesisId": "A",
        "location": "accounts.rs:connect_gmail:entry",
        "message": "Gmail OAuth connection initiated",
        "data": {},
        "timestamp": chrono::Utc::now().timestamp_millis()
    });
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
        use std::io::Write;
        let _ = writeln!(file, "{}", log_entry);
    }
    // #endregion

    // Load OAuth config
    let config = load_oauth_config().map_err(|e| {
        // #region agent log
        let log_entry = serde_json::json!({
            "sessionId": "debug-session",
            "runId": "run1",
            "hypothesisId": "C",
            "location": "accounts.rs:connect_gmail:config_error",
            "message": "Failed to load OAuth config",
            "data": {"error": e.to_string()},
            "timestamp": chrono::Utc::now().timestamp_millis()
        });
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
            use std::io::Write;
            let _ = writeln!(file, "{}", log_entry);
        }
        // #endregion
        format!("Failed to load OAuth config: {}", e)
    })?;

    // #region agent log
    let log_entry = serde_json::json!({
        "sessionId": "debug-session",
        "runId": "run1",
        "hypothesisId": "C",
        "location": "accounts.rs:connect_gmail:config_loaded",
        "message": "OAuth config loaded",
        "data": {"has_client_id": !config.client_id.is_empty(), "has_client_secret": !config.client_secret.is_empty()},
        "timestamp": chrono::Utc::now().timestamp_millis()
    });
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
        use std::io::Write;
        let _ = writeln!(file, "{}", log_entry);
    }
    // #endregion

    // Create OAuth client
    let oauth = GmailOAuth::new(config).map_err(|e| {
        // #region agent log
        let log_entry = serde_json::json!({
            "sessionId": "debug-session",
            "runId": "run1",
            "hypothesisId": "C",
            "location": "accounts.rs:connect_gmail:oauth_init_error",
            "message": "Failed to initialize OAuth client",
            "data": {"error": e.to_string()},
            "timestamp": chrono::Utc::now().timestamp_millis()
        });
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
            use std::io::Write;
            let _ = writeln!(file, "{}", log_entry);
        }
        // #endregion
        format!("Failed to initialize OAuth: {}", e)
    })?;

    // Generate auth URL
    let (auth_url, csrf_token) = oauth.get_auth_url();

    // #region agent log
    let log_entry = serde_json::json!({
        "sessionId": "debug-session",
        "runId": "run1",
        "hypothesisId": "A",
        "location": "accounts.rs:connect_gmail:auth_url_generated",
        "message": "OAuth auth URL generated",
        "data": {"url_length": auth_url.len(), "has_csrf": !csrf_token.is_empty()},
        "timestamp": chrono::Utc::now().timestamp_millis()
    });
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
        use std::io::Write;
        let _ = writeln!(file, "{}", log_entry);
    }
    // #endregion

    // Store CSRF token temporarily (in production, use proper session storage)
    // For now, we'll return the URL and handle callback separately

    // Open browser using Tauri shell
    // Note: In a real implementation, we'd use tauri::api::shell::open
    // For now, we'll return the URL and let the frontend handle opening it

    // #region agent log
    let log_entry = serde_json::json!({
        "sessionId": "debug-session",
        "runId": "run1",
        "hypothesisId": "A",
        "location": "accounts.rs:connect_gmail:success",
        "message": "OAuth flow initiated successfully",
        "data": {"auth_url_returned": true},
        "timestamp": chrono::Utc::now().timestamp_millis()
    });
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open("/Users/Ram/Desktop/Email_Agent/.cursor/debug.log") {
        use std::io::Write;
        let _ = writeln!(file, "{}", log_entry);
    }
    // #endregion

    Ok(auth_url)
}

#[derive(Deserialize)]
struct GoogleClientSecret {
    #[serde(rename = "installed")]
    installed: Option<GoogleOAuthCredentials>,
    #[serde(rename = "web")]
    web: Option<GoogleOAuthCredentials>,
}

#[derive(Deserialize)]
struct GoogleOAuthCredentials {
    #[serde(rename = "client_id")]
    client_id: String,
    #[serde(rename = "client_secret")]
    client_secret: String,
    #[serde(rename = "redirect_uris")]
    redirect_uris: Option<Vec<String>>,
}

fn load_oauth_config() -> Result<OAuthConfig, Box<dyn std::error::Error>> {
    // Try to load from Google client_secret.json file first
    let config_dir = dirs::config_dir()
        .ok_or("Could not find config directory")?
        .join("MailAgent");
    
    let client_secret_file = config_dir.join("config").join("client_secret.json");
    let oauth_config_file = config_dir.join("oauth_config.json");
    
    // Try Google's client_secret.json format
    if client_secret_file.exists() {
        let content = fs::read_to_string(&client_secret_file)?;
        let google_secret: GoogleClientSecret = serde_json::from_str(&content)?;
        
        let credentials = google_secret.installed
            .or(google_secret.web)
            .ok_or("Invalid client_secret.json format")?;
        
        let redirect_uri = credentials.redirect_uris
            .and_then(|uris| uris.first().cloned())
            .unwrap_or_else(|| "http://localhost:8080/oauth/callback".to_string());
        
        return Ok(OAuthConfig {
            client_id: credentials.client_id,
            client_secret: credentials.client_secret,
            redirect_uri,
        });
    }
    
    // Try custom oauth_config.json format
    if oauth_config_file.exists() {
        let content = fs::read_to_string(&oauth_config_file)?;
        let config: OAuthConfig = serde_json::from_str(&content)?;
        return Ok(config);
    }

    // Fall back to environment variables
    let client_id = std::env::var("GMAIL_CLIENT_ID")
        .unwrap_or_else(|_| "YOUR_CLIENT_ID".to_string());
    let client_secret = std::env::var("GMAIL_CLIENT_SECRET")
        .unwrap_or_else(|_| "YOUR_CLIENT_SECRET".to_string());
    
    // Check if we have real credentials
    if client_id == "YOUR_CLIENT_ID" || client_secret == "YOUR_CLIENT_SECRET" {
        return Err(format!(
            "OAuth credentials not configured.\n\n\
            To set up Gmail OAuth:\n\
            1. Get credentials from Google Cloud Console\n\
            2. Save as: ~/Library/Application Support/MailAgent/config/client_secret.json\n\
            3. Or set environment variables: GMAIL_CLIENT_ID and GMAIL_CLIENT_SECRET\n\n\
            See docs/SETUP.md for detailed instructions."
        ).into());
    }

    Ok(OAuthConfig {
        client_id,
        client_secret,
        redirect_uri: "http://localhost:8080/oauth/callback".to_string(),
    })
}
