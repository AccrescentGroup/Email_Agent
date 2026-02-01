use crate::models::{OllamaProvider, LLMProvider};
use anyhow::Result;

const DEFAULT_EMBEDDING_MODEL: &str = "nomic-embed-text";

pub struct Embedder {
    provider: OllamaProvider,
    model: String,
}

impl Default for Embedder {
    fn default() -> Self {
        Self::new(DEFAULT_EMBEDDING_MODEL.to_string())
    }
}

impl Embedder {
    pub fn new(model: String) -> Self {
        Self {
            provider: OllamaProvider::default(),
            model,
        }
    }

    /// Generate embedding for a single text
    pub async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let response = self.provider.embed(text, &self.model).await?;
        Ok(response.embedding)
    }

    /// Generate embeddings for multiple texts
    pub async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        let mut embeddings = Vec::with_capacity(texts.len());
        
        for text in texts {
            let embedding = self.embed(text).await?;
            embeddings.push(embedding);
        }
        
        Ok(embeddings)
    }

    /// Check if the embedding model is available
    pub async fn is_available(&self) -> bool {
        if !self.provider.is_available().await {
            return false;
        }
        
        self.provider.is_model_available(&self.model).await.unwrap_or(false)
    }

    /// Get the embedding dimension
    pub fn dimension(&self) -> usize {
        // nomic-embed-text produces 768-dimensional embeddings
        768
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_embedder_availability() {
        let embedder = Embedder::default();
        // This will fail if Ollama is not running, which is expected in CI
        let _ = embedder.is_available().await;
    }
}
