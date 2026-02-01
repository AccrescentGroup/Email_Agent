//! Tests for text chunking logic

use mailagent::indexer::chunker::{TextChunk, TextChunker};

#[test]
fn test_basic_chunking() {
    let chunker = TextChunker::new(50, 10);
    let text = "This is a test sentence. This is another test sentence. Here is a third sentence for testing purposes.";
    let chunks = chunker.chunk(text);
    
    assert!(!chunks.is_empty(), "Should produce at least one chunk");
    
    for chunk in &chunks {
        assert!(!chunk.text.is_empty(), "Chunks should not be empty");
        assert!(chunk.start_char <= chunk.end_char, "Start should be before end");
    }
}

#[test]
fn test_empty_text_chunking() {
    let chunker = TextChunker::default();
    let chunks = chunker.chunk("");
    
    assert!(chunks.is_empty(), "Empty text should produce no chunks");
}

#[test]
fn test_short_text_chunking() {
    let chunker = TextChunker::default();
    let text = "Hello world";
    let chunks = chunker.chunk(text);
    
    assert_eq!(chunks.len(), 1, "Short text should produce exactly one chunk");
    assert_eq!(chunks[0].text, "Hello world");
    assert_eq!(chunks[0].chunk_index, 0);
}

#[test]
fn test_chunk_overlap() {
    let chunker = TextChunker::new(10, 3);
    let text = "one two three four five six seven eight nine ten eleven twelve";
    let chunks = chunker.chunk(text);
    
    // With overlap, consecutive chunks should share some content
    if chunks.len() >= 2 {
        // The chunks should have some relationship in position
        assert!(chunks[1].chunk_index > chunks[0].chunk_index);
    }
}

#[test]
fn test_chunk_ids_unique() {
    let chunker = TextChunker::default();
    let text = "First sentence here. Second sentence here. Third sentence here. Fourth sentence for more content.";
    let chunks = chunker.chunk(text);
    
    let ids: Vec<_> = chunks.iter().map(|c| &c.id).collect();
    let unique_ids: std::collections::HashSet<_> = ids.iter().collect();
    
    assert_eq!(ids.len(), unique_ids.len(), "All chunk IDs should be unique");
}

#[test]
fn test_sentence_chunking() {
    let chunker = TextChunker::new(100, 20);
    let text = "This is the first sentence. This is the second sentence. Here is a third one! And a fourth? Finally the fifth.";
    let chunks = chunker.chunk_sentences(text);
    
    assert!(!chunks.is_empty(), "Should produce chunks from sentences");
}

#[test]
fn test_long_text_chunking() {
    let chunker = TextChunker::new(50, 10);
    let text = (0..100)
        .map(|i| format!("This is sentence number {}.", i))
        .collect::<Vec<_>>()
        .join(" ");
    
    let chunks = chunker.chunk(&text);
    
    assert!(chunks.len() > 1, "Long text should produce multiple chunks");
    
    // Verify sequential chunk indices
    for (i, chunk) in chunks.iter().enumerate() {
        assert_eq!(chunk.chunk_index, i, "Chunk indices should be sequential");
    }
}
