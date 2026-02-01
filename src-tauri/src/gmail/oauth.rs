use anyhow::Result;
use oauth2::{
    basic::BasicClient, AuthUrl, ClientId, ClientSecret, RedirectUrl, TokenUrl,
    AuthorizationCode, TokenResponse, RefreshToken,
    reqwest::async_http_client,
};
use serde::{Deserialize, Serialize};

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenData {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

pub struct GmailOAuth {
    client: BasicClient,
}

impl GmailOAuth {
    pub fn new(config: OAuthConfig) -> Result<Self> {
        let client = BasicClient::new(
            ClientId::new(config.client_id),
            Some(ClientSecret::new(config.client_secret)),
            AuthUrl::new(GOOGLE_AUTH_URL.to_string())?,
            Some(TokenUrl::new(GOOGLE_TOKEN_URL.to_string())?),
        )
        .set_redirect_uri(RedirectUrl::new(config.redirect_uri)?);

        Ok(Self { client })
    }

    /// Generate the OAuth authorization URL
    pub fn get_auth_url(&self) -> (String, String) {
        use oauth2::{CsrfToken, Scope};
        
        let (auth_url, csrf_token) = self
            .client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("https://www.googleapis.com/auth/gmail.readonly".to_string()))
            .add_scope(Scope::new("https://www.googleapis.com/auth/gmail.send".to_string()))
            .add_scope(Scope::new("https://www.googleapis.com/auth/gmail.modify".to_string()))
            .add_extra_param("access_type", "offline")
            .add_extra_param("prompt", "consent")
            .url();

        (auth_url.to_string(), csrf_token.secret().clone())
    }

    /// Exchange authorization code for tokens
    pub async fn exchange_code(&self, code: &str) -> Result<TokenData> {
        let token_result = self
            .client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .request_async(async_http_client)
            .await
            .map_err(|e| anyhow::anyhow!("Token exchange failed: {}", e))?;

        let expires_at = token_result.expires_in().map(|d| {
            chrono::Utc::now().timestamp() + d.as_secs() as i64
        });

        Ok(TokenData {
            access_token: token_result.access_token().secret().clone(),
            refresh_token: token_result.refresh_token().map(|t| t.secret().clone()),
            expires_at,
        })
    }

    /// Refresh an expired access token
    pub async fn refresh_token(&self, refresh_token: &str) -> Result<TokenData> {
        let token_result = self
            .client
            .exchange_refresh_token(&RefreshToken::new(refresh_token.to_string()))
            .request_async(async_http_client)
            .await
            .map_err(|e| anyhow::anyhow!("Token refresh failed: {}", e))?;

        let expires_at = token_result.expires_in().map(|d| {
            chrono::Utc::now().timestamp() + d.as_secs() as i64
        });

        Ok(TokenData {
            access_token: token_result.access_token().secret().clone(),
            refresh_token: token_result.refresh_token().map(|t| t.secret().clone()),
            expires_at,
        })
    }
}

/// Default OAuth config for development
/// In production, these should be loaded from a secure configuration
pub fn default_oauth_config() -> OAuthConfig {
    OAuthConfig {
        client_id: std::env::var("GMAIL_CLIENT_ID")
            .unwrap_or_else(|_| "YOUR_CLIENT_ID".to_string()),
        client_secret: std::env::var("GMAIL_CLIENT_SECRET")
            .unwrap_or_else(|_| "YOUR_CLIENT_SECRET".to_string()),
        redirect_uri: "http://localhost:8080/oauth/callback".to_string(),
    }
}
