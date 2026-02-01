use crate::db::models::Model;
use crate::models::OllamaProvider;
use crate::models::provider::LLMProvider;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelStatus {
    pub ollama_available: bool,
    pub models: Vec<Model>,
}

// Known models with their sizes
const KNOWN_MODELS: &[(&str, &str, &str)] = &[
    ("llama3.2:3b", "Llama 3.2 3B", "2.0 GB"),
    ("llama3.2:1b", "Llama 3.2 1B", "1.3 GB"),
    ("llama3:8b", "Llama 3 8B", "4.7 GB"),
    ("mistral:7b", "Mistral 7B", "4.1 GB"),
    ("phi3:mini", "Phi-3 Mini", "2.3 GB"),
    ("nomic-embed-text", "Nomic Embed Text", "274 MB"),
];

#[tauri::command]
pub async fn list_models() -> Result<Vec<Model>, String> {
    let provider = OllamaProvider::default();
    
    let downloaded_models = if provider.is_available().await {
        provider.list_models().await.unwrap_or_default()
    } else {
        vec![]
    };

    let downloaded_ids: Vec<String> = downloaded_models.iter().map(|m| m.id.clone()).collect();

    Ok(KNOWN_MODELS
        .iter()
        .map(|(id, name, size)| Model {
            id: id.to_string(),
            name: name.to_string(),
            size: size.to_string(),
            downloaded: downloaded_ids.iter().any(|d| d.starts_with(id)),
        })
        .collect())
}

#[tauri::command]
pub async fn get_model_status() -> Result<ModelStatus, String> {
    let provider = OllamaProvider::default();
    let ollama_available = provider.is_available().await;

    let models = list_models().await?;

    Ok(ModelStatus {
        ollama_available,
        models,
    })
}

#[tauri::command]
pub async fn download_model(model_id: String) -> Result<(), String> {
    let provider = OllamaProvider::default();
    
    if !provider.is_available().await {
        return Err("Ollama is not running. Please start Ollama first.".to_string());
    }

    provider
        .pull_model(&model_id)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}
