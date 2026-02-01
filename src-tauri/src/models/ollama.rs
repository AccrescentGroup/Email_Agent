use super::provider::{ChatMessage, EmbeddingResponse, GenerateResponse, LLMProvider, ModelInfo};
use anyhow::Result;
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const DEFAULT_OLLAMA_URL: &str = "http://localhost:11434";

pub struct OllamaProvider {
    client: Client,
    base_url: String,
}

impl Default for OllamaProvider {
    fn default() -> Self {
        Self::new(DEFAULT_OLLAMA_URL.to_string())
    }
}

impl OllamaProvider {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }
}

// Ollama API types
#[derive(Debug, Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaGenerateResponse {
    response: String,
    model: String,
    done: bool,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<OllamaChatMessage>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: OllamaChatMessage,
    model: String,
    done: bool,
}

#[derive(Debug, Serialize)]
struct EmbedRequest {
    model: String,
    prompt: String,
}

#[derive(Debug, Deserialize)]
struct OllamaEmbedResponse {
    embedding: Vec<f32>,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
    size: u64,
    details: Option<OllamaModelDetails>,
}

#[derive(Debug, Deserialize)]
struct OllamaModelDetails {
    parameter_size: Option<String>,
}

#[derive(Debug, Serialize)]
struct PullRequest {
    name: String,
    stream: bool,
}

#[async_trait]
impl LLMProvider for OllamaProvider {
    async fn is_available(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);
        self.client.get(&url).send().await.is_ok()
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let url = format!("{}/api/tags", self.base_url);
        let response: OllamaTagsResponse = self.client
            .get(&url)
            .send()
            .await?
            .json()
            .await?;

        Ok(response
            .models
            .into_iter()
            .map(|m| ModelInfo {
                id: m.name.clone(),
                name: m.name,
                size: m.size,
                downloaded: true, // If it's in the list, it's downloaded
                parameter_size: m.details.and_then(|d| d.parameter_size),
            })
            .collect())
    }

    async fn generate(&self, prompt: &str, model: &str) -> Result<GenerateResponse> {
        let url = format!("{}/api/generate", self.base_url);
        let request = GenerateRequest {
            model: model.to_string(),
            prompt: prompt.to_string(),
            stream: false,
        };

        let response: OllamaGenerateResponse = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        Ok(GenerateResponse {
            text: response.response,
            model: response.model,
            done: response.done,
        })
    }

    async fn chat(&self, messages: Vec<ChatMessage>, model: &str) -> Result<GenerateResponse> {
        let url = format!("{}/api/chat", self.base_url);
        let request = ChatRequest {
            model: model.to_string(),
            messages: messages
                .into_iter()
                .map(|m| OllamaChatMessage {
                    role: m.role,
                    content: m.content,
                })
                .collect(),
            stream: false,
        };

        let response: OllamaChatResponse = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        Ok(GenerateResponse {
            text: response.message.content,
            model: response.model,
            done: response.done,
        })
    }

    async fn embed(&self, text: &str, model: &str) -> Result<EmbeddingResponse> {
        let url = format!("{}/api/embeddings", self.base_url);
        let request = EmbedRequest {
            model: model.to_string(),
            prompt: text.to_string(),
        };

        let response: OllamaEmbedResponse = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .json()
            .await?;

        Ok(EmbeddingResponse {
            embedding: response.embedding,
        })
    }

    async fn pull_model(&self, model: &str) -> Result<()> {
        let url = format!("{}/api/pull", self.base_url);
        let request = PullRequest {
            name: model.to_string(),
            stream: false,
        };

        self.client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        Ok(())
    }

    async fn is_model_available(&self, model: &str) -> Result<bool> {
        let models = self.list_models().await?;
        Ok(models.iter().any(|m| m.id == model || m.name == model))
    }
}
