use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const GMAIL_API_BASE: &str = "https://gmail.googleapis.com/gmail/v1";

pub struct GmailClient {
    client: Client,
    access_token: String,
}

#[derive(Debug, Deserialize)]
pub struct MessageListResponse {
    pub messages: Option<Vec<MessageRef>>,
    #[serde(rename = "nextPageToken")]
    pub next_page_token: Option<String>,
    #[serde(rename = "resultSizeEstimate")]
    pub result_size_estimate: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct MessageRef {
    pub id: String,
    #[serde(rename = "threadId")]
    pub thread_id: String,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub id: String,
    #[serde(rename = "threadId")]
    pub thread_id: String,
    #[serde(rename = "labelIds")]
    pub label_ids: Option<Vec<String>>,
    pub snippet: Option<String>,
    pub payload: Option<MessagePart>,
    #[serde(rename = "internalDate")]
    pub internal_date: Option<String>,
    #[serde(rename = "historyId")]
    pub history_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MessagePart {
    #[serde(rename = "partId")]
    pub part_id: Option<String>,
    #[serde(rename = "mimeType")]
    pub mime_type: Option<String>,
    pub filename: Option<String>,
    pub headers: Option<Vec<Header>>,
    pub body: Option<MessagePartBody>,
    pub parts: Option<Vec<MessagePart>>,
}

#[derive(Debug, Deserialize)]
pub struct Header {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct MessagePartBody {
    #[serde(rename = "attachmentId")]
    pub attachment_id: Option<String>,
    pub size: Option<i64>,
    pub data: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Profile {
    #[serde(rename = "emailAddress")]
    pub email_address: String,
    #[serde(rename = "messagesTotal")]
    pub messages_total: Option<i64>,
    #[serde(rename = "threadsTotal")]
    pub threads_total: Option<i64>,
    #[serde(rename = "historyId")]
    pub history_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HistoryListResponse {
    pub history: Option<Vec<History>>,
    #[serde(rename = "nextPageToken")]
    pub next_page_token: Option<String>,
    #[serde(rename = "historyId")]
    pub history_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct History {
    pub id: String,
    pub messages: Option<Vec<MessageRef>>,
    #[serde(rename = "messagesAdded")]
    pub messages_added: Option<Vec<MessageAdded>>,
    #[serde(rename = "messagesDeleted")]
    pub messages_deleted: Option<Vec<MessageDeleted>>,
}

#[derive(Debug, Deserialize)]
pub struct MessageAdded {
    pub message: MessageRef,
}

#[derive(Debug, Deserialize)]
pub struct MessageDeleted {
    pub message: MessageRef,
}

#[derive(Debug, Serialize)]
pub struct SendMessageRequest {
    pub raw: String,
}

#[derive(Debug, Deserialize)]
pub struct Attachment {
    pub size: i64,
    pub data: String,
}

impl GmailClient {
    pub fn new(access_token: String) -> Self {
        Self {
            client: Client::new(),
            access_token,
        }
    }

    /// Get user profile information
    pub async fn get_profile(&self) -> Result<Profile> {
        let url = format!("{}/users/me/profile", GMAIL_API_BASE);
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?
            .json::<Profile>()
            .await?;
        Ok(response)
    }

    /// List messages in inbox
    pub async fn list_messages(
        &self,
        max_results: u32,
        page_token: Option<&str>,
        query: Option<&str>,
    ) -> Result<MessageListResponse> {
        let mut url = format!(
            "{}/users/me/messages?maxResults={}",
            GMAIL_API_BASE, max_results
        );

        if let Some(token) = page_token {
            url.push_str(&format!("&pageToken={}", token));
        }

        if let Some(q) = query {
            url.push_str(&format!("&q={}", urlencoding::encode(q)));
        }

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?
            .json::<MessageListResponse>()
            .await?;
        Ok(response)
    }

    /// Get a specific message
    pub async fn get_message(&self, message_id: &str) -> Result<Message> {
        let url = format!("{}/users/me/messages/{}", GMAIL_API_BASE, message_id);
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?
            .json::<Message>()
            .await?;
        Ok(response)
    }

    /// Get message history for incremental sync
    pub async fn list_history(
        &self,
        start_history_id: &str,
        page_token: Option<&str>,
    ) -> Result<HistoryListResponse> {
        let mut url = format!(
            "{}/users/me/history?startHistoryId={}",
            GMAIL_API_BASE, start_history_id
        );

        if let Some(token) = page_token {
            url.push_str(&format!("&pageToken={}", token));
        }

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?
            .json::<HistoryListResponse>()
            .await?;
        Ok(response)
    }

    /// Get an attachment
    pub async fn get_attachment(&self, message_id: &str, attachment_id: &str) -> Result<Attachment> {
        let url = format!(
            "{}/users/me/messages/{}/attachments/{}",
            GMAIL_API_BASE, message_id, attachment_id
        );
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?
            .json::<Attachment>()
            .await?;
        Ok(response)
    }

    /// Send an email
    pub async fn send_message(&self, raw_message: &str) -> Result<Message> {
        let url = format!("{}/users/me/messages/send", GMAIL_API_BASE);
        let body = SendMessageRequest {
            raw: raw_message.to_string(),
        };
        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .json(&body)
            .send()
            .await?
            .json::<Message>()
            .await?;
        Ok(response)
    }
}

/// Extract header value from message
pub fn get_header(message: &Message, name: &str) -> Option<String> {
    message.payload.as_ref().and_then(|payload| {
        payload.headers.as_ref().and_then(|headers| {
            headers
                .iter()
                .find(|h| h.name.eq_ignore_ascii_case(name))
                .map(|h| h.value.clone())
        })
    })
}

/// Extract body text from message
pub fn get_body_text(message: &Message) -> Option<String> {
    fn extract_text(part: &MessagePart) -> Option<String> {
        // Check if this part is plain text
        if let Some(mime_type) = &part.mime_type {
            if mime_type == "text/plain" {
                if let Some(body) = &part.body {
                    if let Some(data) = &body.data {
                        // Decode base64url
                        return base64_url_decode(data).ok();
                    }
                }
            }
        }

        // Recursively check parts
        if let Some(parts) = &part.parts {
            for p in parts {
                if let Some(text) = extract_text(p) {
                    return Some(text);
                }
            }
        }

        None
    }

    message.payload.as_ref().and_then(extract_text)
}

/// Decode base64url encoded string
pub fn base64_url_decode(data: &str) -> Result<String> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let bytes = URL_SAFE_NO_PAD.decode(data)?;
    Ok(String::from_utf8(bytes)?)
}

/// Encode message as base64url for sending
pub fn encode_message_for_send(
    from: &str,
    to: &str,
    subject: &str,
    body: &str,
    cc: Option<&str>,
    bcc: Option<&str>,
) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    
    let mut message = format!(
        "From: {}\r\nTo: {}\r\nSubject: {}\r\nContent-Type: text/plain; charset=utf-8\r\n",
        from, to, subject
    );

    if let Some(cc_addr) = cc {
        message.push_str(&format!("Cc: {}\r\n", cc_addr));
    }

    if let Some(bcc_addr) = bcc {
        message.push_str(&format!("Bcc: {}\r\n", bcc_addr));
    }

    message.push_str(&format!("\r\n{}", body));

    URL_SAFE_NO_PAD.encode(message.as_bytes())
}
