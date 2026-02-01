use anyhow::Result;
use std::path::Path;

pub struct TextExtractor;

impl TextExtractor {
    /// Extract text from HTML content
    pub fn extract_html(html: &str) -> String {
        // Simple HTML to text conversion
        // Remove script and style tags first
        let no_script = remove_tag_content(html, "script");
        let no_style = remove_tag_content(&no_script, "style");
        
        // Remove all HTML tags
        let mut text = String::new();
        let mut in_tag = false;
        
        for c in no_style.chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }
        
        // Decode HTML entities
        let text = text
            .replace("&nbsp;", " ")
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'");
        
        // Normalize whitespace
        normalize_whitespace(&text)
    }

    /// Extract text from a file based on its type
    pub fn extract_file(path: &Path) -> Result<String> {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        match extension.as_str() {
            "txt" | "md" | "csv" | "json" | "xml" | "html" | "htm" => {
                let content = std::fs::read_to_string(path)?;
                if extension == "html" || extension == "htm" {
                    Ok(Self::extract_html(&content))
                } else {
                    Ok(content)
                }
            }
            "pdf" => Self::extract_pdf(path),
            "docx" => Self::extract_docx(path),
            _ => Err(anyhow::anyhow!("Unsupported file type: {}", extension)),
        }
    }

    /// Extract text from PDF
    fn extract_pdf(path: &Path) -> Result<String> {
        // Use pdf-extract crate
        let bytes = std::fs::read(path)?;
        
        match pdf_extract::extract_text_from_mem(&bytes) {
            Ok(text) => Ok(normalize_whitespace(&text)),
            Err(e) => {
                tracing::warn!("Failed to extract PDF text: {}", e);
                Err(anyhow::anyhow!("PDF extraction failed: {}", e))
            }
        }
    }

    /// Extract text from DOCX
    fn extract_docx(path: &Path) -> Result<String> {
        // Simple DOCX extraction using the docx crate
        // DOCX files are ZIP archives with XML content
        let file = std::fs::File::open(path)?;
        let mut archive = zip::ZipArchive::new(file)?;
        
        // Read document.xml which contains the main content
        let mut doc_xml = String::new();
        if let Ok(mut file) = archive.by_name("word/document.xml") {
            use std::io::Read;
            file.read_to_string(&mut doc_xml)?;
        }
        
        // Extract text from XML (simplified)
        let text = extract_xml_text(&doc_xml);
        Ok(normalize_whitespace(&text))
    }
}

/// Remove content between specific HTML tags
fn remove_tag_content(html: &str, tag: &str) -> String {
    let open_tag = format!("<{}", tag);
    let close_tag = format!("</{}>", tag);
    
    let mut result = html.to_string();
    
    while let Some(start) = result.to_lowercase().find(&open_tag) {
        if let Some(end) = result.to_lowercase()[start..].find(&close_tag) {
            let end = start + end + close_tag.len();
            result = format!("{}{}", &result[..start], &result[end..]);
        } else {
            break;
        }
    }
    
    result
}

/// Normalize whitespace in text
fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

/// Extract text content from XML (simplified)
fn extract_xml_text(xml: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    
    for c in xml.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                text.push(' '); // Add space after tags
            }
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_extraction() {
        let html = "<html><body><p>Hello <b>World</b>!</p></body></html>";
        let text = TextExtractor::extract_html(html);
        assert_eq!(text, "Hello World!");
    }

    #[test]
    fn test_html_with_script() {
        let html = "<html><script>alert('hi');</script><body>Content</body></html>";
        let text = TextExtractor::extract_html(html);
        assert_eq!(text, "Content");
    }
}
