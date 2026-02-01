# MailAgent Architecture

## Overview

MailAgent is a desktop application built with Tauri (Rust backend) and React (TypeScript frontend). It provides a ChatGPT-style interface for email management with local RAG, email drafting/sending, and automation capabilities.

## System Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           macOS Application                              │
├─────────────────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │                    React Frontend (TypeScript)                   │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │    │
│  │  │   Sidebar   │  │  Chat View  │  │   Settings/Accounts    │  │    │
│  │  │  Chat List  │  │  Messages   │  │   Automations Page     │  │    │
│  │  │  Search     │  │  Input      │  │   Model Manager        │  │    │
│  │  └─────────────┘  └─────────────┘  └─────────────────────────┘  │    │
│  │                                                                  │    │
│  │  ┌─────────────────────────────────────────────────────────┐    │    │
│  │  │              Zustand State Management                    │    │    │
│  │  │  authStore | chatStore | uiStore | themeStore           │    │    │
│  │  └─────────────────────────────────────────────────────────┘    │    │
│  └─────────────────────────────────────────────────────────────────┘    │
│                                    │                                     │
│                              Tauri IPC                                   │
│                                    │                                     │
│  ┌─────────────────────────────────────────────────────────────────┐    │
│  │                    Rust Backend (Tauri)                          │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │    │
│  │  │  Commands   │  │   Gmail     │  │     Agent Runtime       │  │    │
│  │  │  (IPC API)  │  │   OAuth     │  │   Intent Detection      │  │    │
│  │  │             │  │   Sync      │  │   Tool Execution        │  │    │
│  │  └─────────────┘  └─────────────┘  └─────────────────────────┘  │    │
│  │                                                                  │    │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────────┐  │    │
│  │  │  Indexer    │  │  Vector     │  │    Automations          │  │    │
│  │  │  Extract    │  │  LanceDB    │  │    Scheduler            │  │    │
│  │  │  Chunk/Embed│  │  Search     │  │    Executor             │  │    │
│  │  └─────────────┘  └─────────────┘  └─────────────────────────┘  │    │
│  │                                                                  │    │
│  │  ┌─────────────────────────────────────────────────────────┐    │    │
│  │  │                   SQLite Database                        │    │    │
│  │  │  Users | Accounts | Chats | Messages | Emails | etc.    │    │    │
│  │  └─────────────────────────────────────────────────────────┘    │    │
│  └─────────────────────────────────────────────────────────────────┘    │
└─────────────────────────────────────────────────────────────────────────┘
                                    │
                     External Services (Network)
                                    │
              ┌─────────────────────┴─────────────────────┐
              │                                           │
        ┌─────▼─────┐                             ┌──────▼──────┐
        │  Gmail    │                             │   Ollama    │
        │   API     │                             │  (Local)    │
        └───────────┘                             └─────────────┘
```

## Module Breakdown

### Frontend (React/TypeScript)

| Module | Location | Purpose |
|--------|----------|---------|
| Components | `src/components/` | React UI components |
| Stores | `src/stores/` | Zustand state management |
| Services | `src/services/` | Tauri API wrapper |
| Styles | `src/styles/` | Tailwind CSS and theme |
| Utils | `src/lib/` | Utility functions |

### Backend (Rust/Tauri)

| Module | Location | Purpose |
|--------|----------|---------|
| Commands | `src/commands/` | Tauri IPC command handlers |
| Database | `src/db/` | SQLite with migrations |
| Gmail | `src/gmail/` | OAuth, API, sync logic |
| Indexer | `src/indexer/` | Text extraction, chunking |
| Vector | `src/vector/` | LanceDB vector store |
| Agent | `src/agent/` | Intent, tools, memory |
| Models | `src/models/` | LLM provider abstraction |
| Automations | `src/automations/` | Scheduler, executor |
| Storage | `src/storage/` | File path management |
| Utils | `src/utils/` | Crypto, error handling |

## Data Flow

### 1. Email Sync Flow

```
Gmail API → OAuth Token → Fetch Messages → Store Metadata (SQLite)
                                        → Save Body (Filesystem)
                                        → Download Attachments
```

### 2. Indexing Flow

```
Email Body → Text Extraction → Chunking → Embedding (Ollama)
                                       → Vector Storage (LanceDB)
```

### 3. RAG Query Flow

```
User Query → Intent Detection → Query Embedding → Vector Search
                                                → Context Building
                                                → LLM Generation
                                                → Response + Citations
```

### 4. Email Send Flow

```
User Request → Draft Creation → Preview Modal → User Approval
                                             → Gmail API Send
                                             → Confirmation
```

## Database Schema

```sql
-- Core tables
users              -- Local user accounts
accounts           -- Connected email accounts
signatures         -- Email signatures
chats              -- Chat conversations
chat_messages      -- Messages in chats
emails             -- Email metadata
attachments        -- Email attachments
sync_state         -- Sync progress tracking
automations        -- Automation definitions
automation_runs    -- Automation execution logs
style_memory       -- User preferences
settings           -- User settings
```

## Security Model

### Authentication
- Local password-based auth
- Passwords hashed with Argon2
- Session management in memory

### Data Encryption
- OAuth tokens encrypted with AES-256-GCM
- Encryption key derived from user password
- Per-user data isolation

### Data Isolation
- Each user has separate SQLite database
- Separate vector store per user
- File storage separated by user ID

## Technology Decisions

### Why Tauri?
- Native macOS performance
- Smaller bundle size than Electron
- Rust for security-critical operations
- Web technologies for rapid UI development

### Why SQLite?
- Single-file database, easy backup
- No server required
- Excellent read performance
- Built-in full-text search capability

### Why LanceDB?
- Embedded vector database
- No external server required
- Efficient similarity search
- Apache Arrow format for speed

### Why Ollama?
- Local LLM inference
- Privacy-first (no data leaves device)
- Model management built-in
- Simple HTTP API

## Performance Considerations

### Indexing
- Chunking with overlap for context
- Batch embedding generation
- Background worker for non-blocking UI

### Search
- Vector similarity for semantic search
- Account-scoped filtering
- Cached embeddings

### UI Responsiveness
- Zustand for efficient state updates
- Debounced search input
- Virtualized lists for large datasets

## Extension Points

### Custom LLM Providers
Implement `LLMProvider` trait to add new providers:

```rust
#[async_trait]
pub trait LLMProvider: Send + Sync {
    async fn generate(&self, prompt: &str, model: &str) -> Result<String>;
    async fn embed(&self, text: &str, model: &str) -> Result<Vec<f32>>;
}
```

### Custom Extractors
Add new file type support in `indexer/extractor.rs`

### Custom Automations
Extend automation triggers and actions in `automations/` module
