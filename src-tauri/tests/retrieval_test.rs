//! Tests for vector retrieval logic

use mailagent::vector::lancedb::{EmailVector, VectorStore};
use tempfile::tempdir;

#[tokio::test]
async fn test_vector_store_creation() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path());
    
    assert!(store.is_ok(), "Should create vector store successfully");
}

#[tokio::test]
async fn test_insert_and_count() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path()).unwrap();
    
    let vectors = vec![
        EmailVector {
            id: "v1".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg1".to_string(),
            source_type: "email_body".to_string(),
            subject: "Test Subject 1".to_string(),
            date: 1700000000,
            chunk_id: "chunk1".to_string(),
            text: "This is test content".to_string(),
            embedding: vec![0.1, 0.2, 0.3, 0.4, 0.5],
        },
        EmailVector {
            id: "v2".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg2".to_string(),
            source_type: "email_body".to_string(),
            subject: "Test Subject 2".to_string(),
            date: 1700000001,
            chunk_id: "chunk2".to_string(),
            text: "This is more test content".to_string(),
            embedding: vec![0.2, 0.3, 0.4, 0.5, 0.6],
        },
    ];
    
    store.insert(vectors).await.unwrap();
    
    let count = store.count().await.unwrap();
    assert_eq!(count, 2, "Should have 2 vectors");
}

#[tokio::test]
async fn test_search_basic() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path()).unwrap();
    
    let vectors = vec![
        EmailVector {
            id: "v1".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg1".to_string(),
            source_type: "email_body".to_string(),
            subject: "Meeting Notes".to_string(),
            date: 1700000000,
            chunk_id: "chunk1".to_string(),
            text: "Meeting about project X".to_string(),
            embedding: vec![0.9, 0.1, 0.0, 0.0, 0.0],
        },
        EmailVector {
            id: "v2".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg2".to_string(),
            source_type: "email_body".to_string(),
            subject: "Lunch Plans".to_string(),
            date: 1700000001,
            chunk_id: "chunk2".to_string(),
            text: "Let's grab lunch tomorrow".to_string(),
            embedding: vec![0.0, 0.0, 0.9, 0.1, 0.0],
        },
    ];
    
    store.insert(vectors).await.unwrap();
    
    // Search with a query embedding similar to first vector
    let query_embedding = vec![0.85, 0.15, 0.0, 0.0, 0.0];
    let results = store.search(&query_embedding, &[], 2).await.unwrap();
    
    assert!(!results.is_empty(), "Should return results");
    assert_eq!(results[0].subject, "Meeting Notes", "First result should be most similar");
}

#[tokio::test]
async fn test_search_account_filter() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path()).unwrap();
    
    let vectors = vec![
        EmailVector {
            id: "v1".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg1".to_string(),
            source_type: "email_body".to_string(),
            subject: "Account 1 Email".to_string(),
            date: 1700000000,
            chunk_id: "chunk1".to_string(),
            text: "Content from account 1".to_string(),
            embedding: vec![0.5, 0.5, 0.0, 0.0, 0.0],
        },
        EmailVector {
            id: "v2".to_string(),
            user_id: 1,
            account_id: 2,
            message_id: "msg2".to_string(),
            source_type: "email_body".to_string(),
            subject: "Account 2 Email".to_string(),
            date: 1700000001,
            chunk_id: "chunk2".to_string(),
            text: "Content from account 2".to_string(),
            embedding: vec![0.5, 0.5, 0.0, 0.0, 0.0],
        },
    ];
    
    store.insert(vectors).await.unwrap();
    
    // Search only account 1
    let query_embedding = vec![0.5, 0.5, 0.0, 0.0, 0.0];
    let results = store.search(&query_embedding, &[1], 10).await.unwrap();
    
    assert_eq!(results.len(), 1, "Should only return results from account 1");
    assert_eq!(results[0].account_id, 1);
}

#[tokio::test]
async fn test_delete_account() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path()).unwrap();
    
    let vectors = vec![
        EmailVector {
            id: "v1".to_string(),
            user_id: 1,
            account_id: 1,
            message_id: "msg1".to_string(),
            source_type: "email_body".to_string(),
            subject: "Account 1".to_string(),
            date: 1700000000,
            chunk_id: "chunk1".to_string(),
            text: "Content".to_string(),
            embedding: vec![0.5, 0.5],
        },
        EmailVector {
            id: "v2".to_string(),
            user_id: 1,
            account_id: 2,
            message_id: "msg2".to_string(),
            source_type: "email_body".to_string(),
            subject: "Account 2".to_string(),
            date: 1700000001,
            chunk_id: "chunk2".to_string(),
            text: "Content".to_string(),
            embedding: vec![0.5, 0.5],
        },
    ];
    
    store.insert(vectors).await.unwrap();
    
    // Delete account 1
    store.delete_account(1).await.unwrap();
    
    let count = store.count().await.unwrap();
    assert_eq!(count, 1, "Should have 1 vector remaining");
}

#[tokio::test]
async fn test_clear() {
    let temp_dir = tempdir().unwrap();
    let store = VectorStore::new(temp_dir.path()).unwrap();
    
    let vectors = vec![EmailVector {
        id: "v1".to_string(),
        user_id: 1,
        account_id: 1,
        message_id: "msg1".to_string(),
        source_type: "email_body".to_string(),
        subject: "Test".to_string(),
        date: 1700000000,
        chunk_id: "chunk1".to_string(),
        text: "Content".to_string(),
        embedding: vec![0.5],
    }];
    
    store.insert(vectors).await.unwrap();
    store.clear().await.unwrap();
    
    let count = store.count().await.unwrap();
    assert_eq!(count, 0, "Should have no vectors after clear");
}
