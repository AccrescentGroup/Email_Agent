use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Response from LLM generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateResponse {
    pub text: String,
    pub model: String,
    pub done: bool,
}

/// Message for chat completion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,  // "user", "assistant", "system"
    pub content: String,
}

/// Embedding response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    pub embedding: Vec<f32>,
}

/// Model information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub downloaded: bool,
    pub parameter_size: Option<String>,
}

/// Trait for LLM providers
#[async_trait]
pub trait LLMProvider: Send + Sync {
    /// Check if the provider is available
    async fn is_available(&self) -> bool;

    /// List available models
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;

    /// Generate text completion
    async fn generate(&self, prompt: &str, model: &str) -> Result<GenerateResponse>;

    /// Generate chat completion
    async fn chat(&self, messages: Vec<ChatMessage>, model: &str) -> Result<GenerateResponse>;

    /// Generate embeddings for text
    async fn embed(&self, text: &str, model: &str) -> Result<EmbeddingResponse>;

    /// Download a model
    async fn pull_model(&self, model: &str) -> Result<()>;

    /// Check if a model is downloaded
    async fn is_model_available(&self, model: &str) -> Result<bool>;
}
