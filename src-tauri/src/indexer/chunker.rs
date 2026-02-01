use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChunk {
    pub id: String,
    pub text: String,
    pub start_char: usize,
    pub end_char: usize,
    pub chunk_index: usize,
}

pub struct TextChunker {
    chunk_size: usize,
    overlap: usize,
}

impl Default for TextChunker {
    fn default() -> Self {
        Self::new(512, 50)
    }
}

impl TextChunker {
    pub fn new(chunk_size: usize, overlap: usize) -> Self {
        Self { chunk_size, overlap }
    }

    /// Split text into overlapping chunks
    pub fn chunk(&self, text: &str) -> Vec<TextChunk> {
        if text.is_empty() {
            return vec![];
        }

        // Tokenize by words for better chunking
        let words: Vec<&str> = text.split_whitespace().collect();
        
        if words.is_empty() {
            return vec![];
        }

        // Estimate words per chunk (rough approximation: 1 token ≈ 0.75 words)
        let words_per_chunk = (self.chunk_size as f32 * 0.75) as usize;
        let words_overlap = (self.overlap as f32 * 0.75) as usize;
        
        let words_per_chunk = words_per_chunk.max(10);
        let words_overlap = words_overlap.min(words_per_chunk / 2);

        let mut chunks = Vec::new();
        let mut start_word = 0;
        let mut chunk_index = 0;

        while start_word < words.len() {
            let end_word = (start_word + words_per_chunk).min(words.len());
            let chunk_words = &words[start_word..end_word];
            let chunk_text = chunk_words.join(" ");

            // Calculate character positions in original text
            let start_char = Self::find_word_position(text, words[start_word]);
            let end_char = if end_word >= words.len() {
                text.len()
            } else {
                Self::find_word_position(text, words[end_word.saturating_sub(1)])
                    + words[end_word.saturating_sub(1)].len()
            };

            chunks.push(TextChunk {
                id: Uuid::new_v4().to_string(),
                text: chunk_text,
                start_char,
                end_char,
                chunk_index,
            });

            chunk_index += 1;

            // Move to next chunk with overlap
            if end_word >= words.len() {
                break;
            }
            
            start_word = if end_word > words_overlap {
                end_word - words_overlap
            } else {
                end_word
            };
        }

        chunks
    }

    /// Find the starting position of a word in text
    fn find_word_position(text: &str, word: &str) -> usize {
        text.find(word).unwrap_or(0)
    }

    /// Chunk text with sentence boundaries preserved
    pub fn chunk_sentences(&self, text: &str) -> Vec<TextChunk> {
        // Split into sentences
        let sentences: Vec<&str> = text
            .split(|c| c == '.' || c == '!' || c == '?')
            .filter(|s| !s.trim().is_empty())
            .collect();

        if sentences.is_empty() {
            return self.chunk(text);
        }

        let mut chunks = Vec::new();
        let mut current_chunk = String::new();
        let mut current_start = 0;
        let mut chunk_index = 0;

        for sentence in sentences {
            let sentence = sentence.trim();
            if sentence.is_empty() {
                continue;
            }

            // Estimate token count (rough)
            let sentence_tokens = sentence.split_whitespace().count();
            let current_tokens = current_chunk.split_whitespace().count();

            if current_tokens + sentence_tokens > self.chunk_size && !current_chunk.is_empty() {
                // Save current chunk
                let end_char = current_start + current_chunk.len();
                chunks.push(TextChunk {
                    id: Uuid::new_v4().to_string(),
                    text: current_chunk.trim().to_string(),
                    start_char: current_start,
                    end_char,
                    chunk_index,
                });
                chunk_index += 1;

                // Start new chunk with overlap (last sentence)
                current_chunk = sentence.to_string() + ". ";
                current_start = text.find(sentence).unwrap_or(end_char);
            } else {
                if !current_chunk.is_empty() {
                    current_chunk.push_str(". ");
                }
                current_chunk.push_str(sentence);
            }
        }

        // Don't forget the last chunk
        if !current_chunk.is_empty() {
            chunks.push(TextChunk {
                id: Uuid::new_v4().to_string(),
                text: current_chunk.trim().to_string(),
                start_char: current_start,
                end_char: text.len(),
                chunk_index,
            });
        }

        chunks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_chunking() {
        let chunker = TextChunker::new(50, 10);
        let text = "This is a test. This is only a test. If this were a real emergency, you would be instructed.";
        let chunks = chunker.chunk(text);
        
        assert!(!chunks.is_empty());
        for chunk in &chunks {
            assert!(!chunk.text.is_empty());
        }
    }

    #[test]
    fn test_empty_text() {
        let chunker = TextChunker::default();
        let chunks = chunker.chunk("");
        assert!(chunks.is_empty());
    }

    #[test]
    fn test_short_text() {
        let chunker = TextChunker::default();
        let text = "Hello world";
        let chunks = chunker.chunk(text);
        
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, "Hello world");
    }
}
