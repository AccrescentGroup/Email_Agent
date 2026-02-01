use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserIntent {
    /// User wants to search for emails
    SearchEmails { query: String },
    
    /// User wants to draft an email
    DraftEmail {
        to: Option<String>,
        subject: Option<String>,
        context: Option<String>,
    },
    
    /// User wants to send an email (after drafting)
    SendEmail { draft_id: String },
    
    /// User is asking a question about their emails
    AskQuestion { question: String },
    
    /// User wants to create an automation
    CreateAutomation { description: String },
    
    /// User wants to manage accounts
    ManageAccounts,
    
    /// General conversation
    GeneralChat { message: String },
    
    /// Unknown intent
    Unknown,
}

pub struct IntentDetector;

impl IntentDetector {
    /// Detect the user's intent from their message
    pub fn detect(message: &str) -> UserIntent {
        let lower = message.to_lowercase();
        
        // Check for email search patterns
        if Self::is_search_intent(&lower) {
            return UserIntent::SearchEmails {
                query: message.to_string(),
            };
        }
        
        // Check for draft/compose patterns
        if Self::is_draft_intent(&lower) {
            return UserIntent::DraftEmail {
                to: Self::extract_recipient(&lower),
                subject: Self::extract_subject(&lower),
                context: Some(message.to_string()),
            };
        }
        
        // Check for send patterns
        if Self::is_send_intent(&lower) {
            return UserIntent::SendEmail {
                draft_id: String::new(), // Will be populated by context
            };
        }
        
        // Check for question patterns
        if Self::is_question(&lower) {
            return UserIntent::AskQuestion {
                question: message.to_string(),
            };
        }
        
        // Default to general chat
        UserIntent::GeneralChat {
            message: message.to_string(),
        }
    }
    
    fn is_search_intent(message: &str) -> bool {
        let search_keywords = [
            "find", "search", "look for", "show me", "get", 
            "emails from", "emails about", "emails with",
            "messages from", "what did", "when did",
        ];
        
        search_keywords.iter().any(|kw| message.contains(kw))
    }
    
    fn is_draft_intent(message: &str) -> bool {
        let draft_keywords = [
            "draft", "compose", "write", "reply to", "respond to",
            "email to", "send an email", "write an email",
        ];
        
        draft_keywords.iter().any(|kw| message.contains(kw))
    }
    
    fn is_send_intent(message: &str) -> bool {
        let send_keywords = [
            "send it", "send the email", "send this", 
            "yes send", "approve", "confirm send",
        ];
        
        send_keywords.iter().any(|kw| message.contains(kw))
    }
    
    fn is_question(message: &str) -> bool {
        message.contains('?') || 
        message.starts_with("what ") ||
        message.starts_with("who ") ||
        message.starts_with("when ") ||
        message.starts_with("where ") ||
        message.starts_with("why ") ||
        message.starts_with("how ")
    }
    
    fn extract_recipient(message: &str) -> Option<String> {
        // Simple extraction - look for patterns like "to john" or "email john"
        let patterns = ["to ", "email "];
        
        for pattern in patterns {
            if let Some(pos) = message.find(pattern) {
                let rest = &message[pos + pattern.len()..];
                let name = rest.split_whitespace().next();
                if let Some(name) = name {
                    return Some(name.to_string());
                }
            }
        }
        
        None
    }
    
    fn extract_subject(message: &str) -> Option<String> {
        // Look for "about" keyword
        if let Some(pos) = message.find("about ") {
            let rest = &message[pos + 6..];
            return Some(rest.trim().to_string());
        }
        
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_intent() {
        let intent = IntentDetector::detect("find emails from John");
        assert!(matches!(intent, UserIntent::SearchEmails { .. }));
    }

    #[test]
    fn test_draft_intent() {
        let intent = IntentDetector::detect("draft an email to Mike about the meeting");
        assert!(matches!(intent, UserIntent::DraftEmail { .. }));
    }

    #[test]
    fn test_question_intent() {
        let intent = IntentDetector::detect("What did Sarah say about the project?");
        assert!(matches!(intent, UserIntent::AskQuestion { .. }));
    }
}
