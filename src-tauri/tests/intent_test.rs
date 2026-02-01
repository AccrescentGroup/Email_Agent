//! Tests for intent detection

use mailagent::agent::intent::{IntentDetector, UserIntent};

#[test]
fn test_search_intent_detection() {
    let cases = vec![
        "find emails from John",
        "search for messages about the project",
        "look for emails from last week",
        "show me emails with attachments",
        "get emails from Sarah",
    ];
    
    for message in cases {
        let intent = IntentDetector::detect(message);
        assert!(
            matches!(intent, UserIntent::SearchEmails { .. }),
            "Should detect search intent for: {}",
            message
        );
    }
}

#[test]
fn test_draft_intent_detection() {
    let cases = vec![
        "draft an email to John",
        "compose a message to the team",
        "write an email about the meeting",
        "reply to Sarah's email",
        "respond to the last message",
    ];
    
    for message in cases {
        let intent = IntentDetector::detect(message);
        assert!(
            matches!(intent, UserIntent::DraftEmail { .. }),
            "Should detect draft intent for: {}",
            message
        );
    }
}

#[test]
fn test_question_intent_detection() {
    let cases = vec![
        "What did John say about the deadline?",
        "Who sent the last email?",
        "When is the meeting scheduled?",
        "Where should we meet?",
        "How do I configure the settings?",
    ];
    
    for message in cases {
        let intent = IntentDetector::detect(message);
        assert!(
            matches!(intent, UserIntent::AskQuestion { .. }),
            "Should detect question intent for: {}",
            message
        );
    }
}

#[test]
fn test_send_intent_detection() {
    let cases = vec![
        "yes send it",
        "send the email",
        "approve",
        "confirm send",
    ];
    
    for message in cases {
        let intent = IntentDetector::detect(message);
        assert!(
            matches!(intent, UserIntent::SendEmail { .. }),
            "Should detect send intent for: {}",
            message
        );
    }
}

#[test]
fn test_general_chat_fallback() {
    let cases = vec![
        "Hello there",
        "Thanks for your help",
        "Good morning",
    ];
    
    for message in cases {
        let intent = IntentDetector::detect(message);
        assert!(
            matches!(intent, UserIntent::GeneralChat { .. }),
            "Should fall back to general chat for: {}",
            message
        );
    }
}

#[test]
fn test_recipient_extraction() {
    let intent = IntentDetector::detect("draft an email to john about the project");
    
    if let UserIntent::DraftEmail { to, subject, .. } = intent {
        assert_eq!(to, Some("john".to_string()));
        assert!(subject.is_some());
    } else {
        panic!("Expected DraftEmail intent");
    }
}
