use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Email vector record stored in LanceDB
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailVector {
    pub id: String,
    pub user_id: i64,
    pub account_id: i64,
    pub message_id: String,
    pub source_type: String,  // "email_body" | "attachment" | "sent"
    pub subject: String,
    pub date: i64,
    pub chunk_id: String,
    pub text: String,
    pub embedding: Vec<f32>,
}

/// Search result from vector store
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub message_id: String,
    pub subject: String,
    pub date: i64,
    pub text: String,
    pub score: f32,
    pub account_id: i64,
}

/// Vector store abstraction for LanceDB
pub struct VectorStore {
    db_path: std::path::PathBuf,
    table_name: String,
}

impl VectorStore {
    /// Create a new vector store
    pub fn new(path: &Path) -> Result<Self> {
        std::fs::create_dir_all(path)?;
        
        Ok(Self {
            db_path: path.to_path_buf(),
            table_name: "email_index".to_string(),
        })
    }

    /// Insert vectors into the store
    pub async fn insert(&self, vectors: Vec<EmailVector>) -> Result<()> {
        if vectors.is_empty() {
            return Ok(());
        }

        // For now, we'll use a simple JSON file-based approach
        // In production, this would use the actual LanceDB API
        let index_file = self.db_path.join(format!("{}.json", self.table_name));
        
        let mut existing: Vec<EmailVector> = if index_file.exists() {
            let content = std::fs::read_to_string(&index_file)?;
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Vec::new()
        };

        // Add new vectors (avoid duplicates)
        let existing_ids: std::collections::HashSet<_> = 
            existing.iter().map(|v| v.id.clone()).collect();
        
        for vector in vectors {
            if !existing_ids.contains(&vector.id) {
                existing.push(vector);
            }
        }

        // Save back
        let content = serde_json::to_string_pretty(&existing)?;
        std::fs::write(&index_file, content)?;

        Ok(())
    }

    /// Search for similar vectors
    pub async fn search(
        &self,
        query_embedding: &[f32],
        account_ids: &[i64],
        limit: usize,
    ) -> Result<Vec<SearchResult>> {
        let index_file = self.db_path.join(format!("{}.json", self.table_name));
        
        if !index_file.exists() {
            return Ok(Vec::new());
        }

        let content = std::fs::read_to_string(&index_file)?;
        let vectors: Vec<EmailVector> = serde_json::from_str(&content)?;

        // Filter by account IDs
        let filtered: Vec<_> = vectors
            .into_iter()
            .filter(|v| account_ids.is_empty() || account_ids.contains(&v.account_id))
            .collect();

        // Calculate cosine similarity and sort
        let mut scored: Vec<_> = filtered
            .into_iter()
            .map(|v| {
                let score = cosine_similarity(query_embedding, &v.embedding);
                (v, score)
            })
            .collect();

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Return top results
        Ok(scored
            .into_iter()
            .take(limit)
            .map(|(v, score)| SearchResult {
                id: v.id,
                message_id: v.message_id,
                subject: v.subject,
                date: v.date,
                text: v.text,
                score,
                account_id: v.account_id,
            })
            .collect())
    }

    /// Delete vectors for an account
    pub async fn delete_account(&self, account_id: i64) -> Result<()> {
        let index_file = self.db_path.join(format!("{}.json", self.table_name));
        
        if !index_file.exists() {
            return Ok(());
        }

        let content = std::fs::read_to_string(&index_file)?;
        let vectors: Vec<EmailVector> = serde_json::from_str(&content)?;

        let filtered: Vec<_> = vectors
            .into_iter()
            .filter(|v| v.account_id != account_id)
            .collect();

        let content = serde_json::to_string_pretty(&filtered)?;
        std::fs::write(&index_file, content)?;

        Ok(())
    }

    /// Clear all vectors
    pub async fn clear(&self) -> Result<()> {
        let index_file = self.db_path.join(format!("{}.json", self.table_name));
        
        if index_file.exists() {
            std::fs::remove_file(&index_file)?;
        }

        Ok(())
    }

    /// Get count of vectors
    pub async fn count(&self) -> Result<usize> {
        let index_file = self.db_path.join(format!("{}.json", self.table_name));
        
        if !index_file.exists() {
            return Ok(0);
        }

        let content = std::fs::read_to_string(&index_file)?;
        let vectors: Vec<EmailVector> = serde_json::from_str(&content)?;

        Ok(vectors.len())
    }
}

/// Calculate cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot_product / (norm_a * norm_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 0.0001);

        let c = vec![0.0, 1.0, 0.0];
        assert!((cosine_similarity(&a, &c)).abs() < 0.0001);
    }

    #[tokio::test]
    async fn test_vector_store() {
        let temp_dir = tempfile::tempdir().unwrap();
        let store = VectorStore::new(temp_dir.path()).unwrap();

        let vectors = vec![EmailVector {
            id: "test1".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg1".to_string(),
            source_type: "email_body".to_string(),
            subject: "Test Subject".to_string(),
            date: 1234567890,
            chunk_id: "chunk1".to_string(),
            text: "Test content".to_string(),
            embedding: vec![0.1, 0.2, 0.3],
        }];

        store.insert(vectors).await.unwrap();
        
        let count = store.count().await.unwrap();
        assert_eq!(count, 1);
    }
}
