# MailAgent - Project Plan & Architecture

## Clarifying Questions

Before implementation, please confirm:

1. **User Authentication**:
   - Should login be password-protected or just profile selection (name-based)?
   - Do you want encryption for stored OAuth tokens?
It should be password-protected with encryption for stored OAuth tokens

2. **Gmail OAuth Flow**:
   - Should OAuth be embedded in-app (webview) or open external browser?
   - Do you have Gmail API credentials (Client ID/Secret) or should we include setup instructions?
make it in-app webview. include setup instructions.

3. **File Storage**:
   - Where should attachments/extracted text be stored? (e.g., `~/Library/Application Support/MailAgent/` or custom path?)
   - Should there be a storage quota/cleanup mechanism?
The above path looks good.. Use this path as default..Include custom path as optional. Not quota/clean-up mechanism for now

4. **Ollama Integration**:
   - Should Ollama be bundled with the app or assumed pre-installed?
   - Which default model should be used? (e.g., `llama3`, `mistral`, `phi-3`)
The app when launched first will be prompted to download the latest model. Show each model with the model size and let user pick the model to download and use.. when a user downloads one and wanted to switch, when then select another model, prompt the option to download by mentioning the size and let them download and use it.. Make it seemless.. Suggest a default model that should be used and package it along with the app.

5. **UI Framework**:
   - Any preference for UI library? (Tailwind CSS, Material-UI, shadcn/ui, or vanilla CSS?)
   - Dark/light theme preference or both?
Choose the best technology for this app (your call) and include both themes with option to switch.

6. **Vector Store Location**:
   - Should LanceDB data be stored per-user in isolated directories?
   - Any size limits or cleanup policies?
If we can have multiple user data stored in a single database and you recommend that pattern, go for one db, otherwise choose multiple. Have a Reset button for each gmail account level and delete all data when user wants to delete their account.

7. **Error Handling**:
   - Should errors be logged to files, console, or both?
   - Do you want crash reporting/telemetry?
both, need crash reporting

8. **Testing**:
   - Unit tests for core logic only, or also integration/E2E tests?
   - Testing framework preference? (Jest, Vitest, etc.)
Unit tests for core logic, and integration/E2E tests. Recommend anything of your choi

---

## Repository Structure

```
MailAgent/
├── src-tauri/                    # Tauri backend (Rust)
│   ├── src/
│   │   ├── main.rs              # Tauri entry point
│   │   ├── commands/            # Tauri command handlers
│   │   │   ├── mod.rs
│   │   │   ├── users.rs
│   │   │   ├── accounts.rs
│   │   │   ├── chats.rs
│   │   │   ├── emails.rs
│   │   │   ├── indexing.rs
│   │   │   ├── retrieval.rs
│   │   │   ├── agent.rs
│   │   │   ├── automations.rs
│   │   │   └── models.rs
│   │   ├── db/                  # Database layer
│   │   │   ├── mod.rs
│   │   │   ├── migrations.rs
│   │   │   └── models.rs
│   │   ├── gmail/               # Gmail connector
│   │   │   ├── mod.rs
│   │   │   ├── oauth.rs
│   │   │   ├── api.rs
│   │   │   └── sync.rs
│   │   ├── indexer/             # Indexing pipeline
│   │   │   ├── mod.rs
│   │   │   ├── extractor.rs     # Text extraction from emails/attachments
│   │   │   ├── chunker.rs       # Text chunking
│   │   │   └── embedder.rs      # Embedding generation
│   │   ├── vector/              # Vector store abstraction
│   │   │   ├── mod.rs
│   │   │   └── lancedb.rs
│   │   ├── agent/               # Agent runtime
│   │   │   ├── mod.rs
│   │   │   ├── intent.rs
│   │   │   ├── tools.rs
│   │   │   └── memory.rs
│   │   ├── automations/         # Automations engine
│   │   │   ├── mod.rs
│   │   │   ├── scheduler.rs
│   │   │   ├── executor.rs
│   │   │   └── logs.rs
│   │   ├── models/              # LLM provider abstraction
│   │   │   ├── mod.rs
│   │   │   ├── provider.rs
│   │   │   ├── ollama.rs
│   │   │   └── openai.rs        # Future: OpenAI adapter
│   │   ├── storage/             # File storage utilities
│   │   │   ├── mod.rs
│   │   │   └── paths.rs
│   │   └── utils/               # Utilities
│   │       ├── mod.rs
│   │       └── errors.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── src/                          # React frontend
│   ├── main.tsx
│   ├── App.tsx
│   ├── components/
│   │   ├── Sidebar/
│   │   │   ├── Sidebar.tsx
│   │   │   ├── ChatList.tsx
│   │   │   ├── AutomationsLink.tsx
│   │   │   └── NewChatButton.tsx
│   │   ├── Chat/
│   │   │   ├── ChatView.tsx
│   │   │   ├── MessageList.tsx
│   │   │   ├── MessageBubble.tsx
│   │   │   ├── Citation.tsx
│   │   │   ├── InputArea.tsx
│   │   │   └── FeedbackControls.tsx
│   │   ├── ChatSettings/
│   │   │   ├── ChatSettingsModal.tsx
│   │   │   ├── AccountSelector.tsx
│   │   │   ├── SignatureSelector.tsx
│   │   │   ├── ModelSelector.tsx
│   │   │   └── ApprovalToggle.tsx
│   │   ├── Automations/
│   │   │   ├── AutomationsPage.tsx
│   │   │   ├── AutomationEditor.tsx
│   │   │   ├── AutomationList.tsx
│   │   │   ├── TestHarness.tsx
│   │   │   └── RunLogs.tsx
│   │   ├── Accounts/
│   │   │   ├── AccountsPage.tsx
│   │   │   ├── AccountList.tsx
│   │   │   └── GmailConnect.tsx
│   │   ├── Login/
│   │   │   └── LoginScreen.tsx
│   │   ├── EmailDraft/
│   │   │   ├── DraftPreview.tsx
│   │   │   └── DraftEditor.tsx
│   │   └── common/
│   │       ├── Button.tsx
│   │       ├── Modal.tsx
│   │       ├── SearchInput.tsx
│   │       └── LoadingSpinner.tsx
│   ├── hooks/
│   │   ├── useChats.ts
│   │   ├── useMessages.ts
│   │   ├── useAccounts.ts
│   │   ├── useModels.ts
│   │   └── useTauri.ts
│   ├── stores/
│   │   ├── authStore.ts         # User session
│   │   ├── chatStore.ts         # Current chat state
│   │   └── uiStore.ts           # UI state (modals, etc.)
│   ├── services/
│   │   ├── tauriApi.ts          # Tauri IPC wrapper
│   │   └── types.ts             # Shared TypeScript types
│   ├── styles/
│   │   ├── globals.css
│   │   └── theme.css
│   └── utils/
│       └── formatters.ts
│
├── tests/                        # Tests
│   ├── rust/
│   │   ├── chunking_test.rs
│   │   ├── retrieval_test.rs
│   │   ├── draft_test.rs
│   │   └── approval_test.rs
│   └── frontend/
│       └── (if needed)
│
├── migrations/                   # SQLite migrations
│   ├── 001_initial_schema.sql
│   ├── 002_add_style_memory.sql
│   └── ...
│
├── docs/                         # Documentation
│   ├── ARCHITECTURE.md
│   ├── API.md
│   └── SETUP.md
│
├── .gitignore
├── package.json
├── tsconfig.json
├── vite.config.ts
├── tailwind.config.js            # If using Tailwind
└── README.md
```

---

## SQLite Schema Design

### Migration 001: Initial Schema

```sql
-- Users table
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
);

-- Email accounts
CREATE TABLE accounts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    provider TEXT NOT NULL DEFAULT 'gmail',
    email_address TEXT NOT NULL,
    auth_ref TEXT NOT NULL,  -- Encrypted OAuth token/refresh token
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(user_id, email_address)
);

-- Signatures
CREATE TABLE signatures (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    is_default INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- Chats
CREATE TABLE chats (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    title TEXT,
    default_model TEXT NOT NULL DEFAULT 'llama3',
    require_send_approval INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- Chat-account associations
CREATE TABLE chat_accounts (
    chat_id INTEGER NOT NULL,
    account_id INTEGER NOT NULL,
    PRIMARY KEY (chat_id, account_id),
    FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE,
    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
);

-- Chat-signature associations
CREATE TABLE chat_signatures (
    chat_id INTEGER NOT NULL,
    signature_id INTEGER NOT NULL,
    is_default INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (chat_id, signature_id),
    FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE,
    FOREIGN KEY (signature_id) REFERENCES signatures(id) ON DELETE CASCADE
);

-- Chat messages
CREATE TABLE chat_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chat_id INTEGER NOT NULL,
    role TEXT NOT NULL,  -- 'user', 'assistant', 'system'
    content TEXT NOT NULL,
    model_used TEXT,
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE
);

-- Emails metadata
CREATE TABLE emails (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    account_id INTEGER NOT NULL,
    message_id TEXT NOT NULL,  -- Gmail message ID
    thread_id TEXT,
    subject TEXT,
    from_address TEXT,
    to_addresses TEXT,  -- JSON array
    cc_addresses TEXT,  -- JSON array
    bcc_addresses TEXT,  -- JSON array
    date INTEGER NOT NULL,
    snippet TEXT,
    body_path TEXT,  -- Path to extracted body text file
    labels_json TEXT,  -- JSON array of labels
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE,
    UNIQUE(account_id, message_id)
);

-- Attachments
CREATE TABLE attachments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    email_id INTEGER NOT NULL,
    filename TEXT NOT NULL,
    mime_type TEXT,
    file_path TEXT NOT NULL,
    extracted_text_path TEXT,  -- Path to extracted text if applicable
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (email_id) REFERENCES emails(id) ON DELETE CASCADE
);

-- Sync state
CREATE TABLE sync_state (
    account_id INTEGER PRIMARY KEY,
    last_history_id TEXT,  -- Gmail history ID for incremental sync
    last_sync_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
);

-- Automations
CREATE TABLE automations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    schedule_cron TEXT,  -- Cron expression or NULL for manual
    accounts_json TEXT NOT NULL,  -- JSON array of account IDs
    prompt TEXT NOT NULL,
    examples_json TEXT,  -- JSON array of example inputs/outputs
    require_send_approval INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

-- Automation runs
CREATE TABLE automation_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    automation_id INTEGER NOT NULL,
    ran_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    status TEXT NOT NULL,  -- 'success', 'failed', 'dry_run'
    summary_json TEXT,  -- JSON object with summary
    logs_path TEXT,  -- Path to detailed logs file
    FOREIGN KEY (automation_id) REFERENCES automations(id) ON DELETE CASCADE
);

-- Style memory
CREATE TABLE style_memory (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL,
    scope TEXT NOT NULL,  -- 'user' or 'chat'
    chat_id_nullable INTEGER,  -- NULL for user-level, chat_id for chat-level
    memory_json TEXT NOT NULL,  -- JSON object with style preferences
    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (chat_id_nullable) REFERENCES chats(id) ON DELETE CASCADE,
    UNIQUE(user_id, scope, chat_id_nullable)
);

-- Indexes for performance
CREATE INDEX idx_emails_user_account ON emails(user_id, account_id);
CREATE INDEX idx_emails_date ON emails(date DESC);
CREATE INDEX idx_chat_messages_chat ON chat_messages(chat_id, created_at);
CREATE INDEX idx_automations_user ON automations(user_id, enabled);
```

---

## Tauri + React Scaffold Plan

### Phase 1: Project Initialization

1. **Initialize Tauri project**
   ```bash
   npm create tauri-app@latest
   # Select: React + TypeScript + Vite
   ```

2. **Install dependencies**
   - Frontend: React, React Router, Zustand (state), Tailwind CSS
   - Tauri: sqlx (SQLite), tokio (async), serde (serialization), reqwest (HTTP)

3. **Configure Tauri**
   - Set app name, bundle ID
   - Configure permissions for file system, network
   - Set up IPC command structure

4. **Set up Rust modules**
   - Create module structure in `src-tauri/src/`
   - Set up error handling with `anyhow`/`thiserror`
   - Configure SQLite connection pool

### Phase 2: Database Layer

1. **SQLite setup**
   - Use `sqlx` with SQLite driver
   - Create migration system (or use `sqlx migrate`)
   - Implement connection per-user (isolated DB files or user_id filtering)

2. **Database models**
   - Define Rust structs for each table
   - Implement CRUD operations
   - Add validation

### Phase 3: Basic UI Shell

1. **Layout structure**
   - Sidebar component (fixed left)
   - Main content area (chat view)
   - Modal system

2. **Routing**
   - Login screen (default)
   - Main app (chats, automations, accounts)
   - Use React Router or conditional rendering

3. **State management**
   - Zustand stores for auth, current chat, UI state
   - Tauri IPC hooks for backend communication

---

## Minimal UI Implementation Plan

### Components Breakdown

#### 1. Sidebar (`Sidebar.tsx`)
- **New Chat Button**: Creates new chat, opens chat view
- **Search Input**: Filters chat list by title
- **"Chat History" Heading**: Static text
- **ChatList Component**: Scrollable list of chats
  - Each item: title (or "New Chat"), last message preview, timestamp
  - Click to open chat
  - Context menu: delete, settings

#### 2. Chat View (`ChatView.tsx`)
- **MessageList**: Renders messages
  - User messages (right-aligned)
  - Assistant messages (left-aligned) with citations
- **InputArea**: Text input + send button + model selector
- **FeedbackControls**: Thumbs up/down, style buttons (if message is assistant)

#### 3. Chat Settings Modal (`ChatSettingsModal.tsx`)
- **AccountSelector**: Multi-select checkboxes for accounts
- **SignatureSelector**: Dropdown with default indicator
- **ModelSelector**: Dropdown of available models
- **ApprovalToggle**: Toggle for `require_send_approval`
- Save/Cancel buttons

#### 4. Search Functionality
- **SearchInput**: In sidebar, filters `ChatList` in real-time
- Debounced search on chat titles

---

## LanceDB Integration Plan

### Vector Store Structure

1. **LanceDB Setup**
   - Use `lancedb` Rust crate (or Python bindings via Tauri command)
   - Store per-user: `{user_data_dir}/vectors/{user_id}/`
   - Table name: `email_index`

2. **Vector Schema**
   ```rust
   struct EmailVector {
       id: String,              // UUID for vector record
       user_id: i64,
       account_id: i64,
       message_id: String,
       source_type: String,     // "email_body" | "attachment" | "sent" | "style"
       subject: String,
       date: i64,
       chunk_id: String,        // UUID for chunk within email
       text: String,            // Chunk text
       embedding: Vec<f32>,    // 768-dim or model-specific
   }
   ```

3. **Indexing Flow**
   - Extract text → chunk (overlapping windows) → generate embeddings → insert into LanceDB
   - Metadata stored in SQLite, vectors in LanceDB
   - Link via `message_id` + `chunk_id`

4. **Retrieval Flow**
   - Query embedding → LanceDB search (filter by `user_id` + `account_id` in chat) → return top K
   - Build citations from metadata

---

## Milestone Breakdown

### M0: Scaffold + Basic UI
- ✅ Tauri + React setup
- ✅ SQLite migrations
- ✅ Sidebar + ChatList + ChatView (static)
- ✅ New chat creation
- ✅ Search chats
- ✅ Chat settings modal (UI only)

### M1: User Profiles
- ✅ Login screen
- ✅ User creation/selection
- ✅ Per-user DB isolation
- ✅ User session persistence

### M2: Gmail Connect
- ✅ Gmail OAuth flow
- ✅ Store auth tokens (encrypted)
- ✅ Read inbox (list emails)
- ✅ View email details
- ✅ Store metadata in SQLite

### M3: Indexing Pipeline
- ✅ Email body extraction
- ✅ Attachment download + text extraction (PDF, DOCX, TXT)
- ✅ Text chunking (overlapping)
- ✅ Embedding generation (via Ollama or local model)
- ✅ LanceDB vector insertion
- ✅ Incremental sync (history API)

### M4: RAG Q&A
- ✅ Query embedding
- ✅ Vector search (scoped to chat accounts)
- ✅ Context building
- ✅ LLM generation with citations
- ✅ Citation UI (subject/date + open link)

### M5: Email Drafting & Sending
- ✅ Draft creation (to/cc/bcc/subject/body)
- ✅ Signature insertion
- ✅ Preview modal
- ✅ Approval gate
- ✅ Send via Gmail API
- ✅ Per-chat settings integration

### M6: Feedback & Style Memory
- ✅ Feedback controls (thumbs, style buttons)
- ✅ Store feedback in style_memory table
- ✅ Inject style into prompts
- ✅ Chat-level + user-level memory

### M7: Automations
- ✅ Automations page UI
- ✅ Create/edit automation
- ✅ Test harness (dry-run on last N emails)
- ✅ Scheduler (cron-based)
- ✅ Run logs viewer
- ✅ Execution engine

### M8: Model Manager
- ✅ Provider abstraction trait
- ✅ Ollama provider
- ✅ Model list/selection
- ✅ Per-message model switching
- ✅ Memory preservation across models

---

## Technology Stack Details

### Rust Dependencies (Cargo.toml)
```toml
[dependencies]
tauri = { version = "1.5", features = ["shell-open"] }
sqlx = { version = "0.7", features = ["runtime-tokio-native-tls", "sqlite"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
reqwest = { version = "0.11", features = ["json"] }
anyhow = "1.0"
thiserror = "1.0"
chrono = "0.4"
oauth2 = "4.4"
base64 = "0.21"
lancedb = "0.4"  # Or use Python bindings via Tauri command
candle-core = "0.3"  # For local embeddings (optional)
# Or use ollama-rs for embeddings
```

### Frontend Dependencies (package.json)
```json
{
  "dependencies": {
    "react": "^18.2.0",
    "react-dom": "^18.2.0",
    "react-router-dom": "^6.20.0",
    "zustand": "^4.4.0",
    "@tauri-apps/api": "^1.5.0",
    "tailwindcss": "^3.3.0",
    "lucide-react": "^0.300.0"
  }
}
```

---

## File Storage Structure

```
~/Library/Application Support/MailAgent/
├── users/
│   └── {user_id}/
│       ├── db.sqlite
│       ├── vectors/
│       │   └── email_index.lance
│       ├── emails/
│       │   └── {email_id}/
│       │       ├── body.txt
│       │       └── attachments/
│       │           └── {attachment_id}_{filename}
│       └── extracted/
│           └── {attachment_id}_extracted.txt
└── logs/
    └── {user_id}/
        └── automation_runs/
            └── {run_id}.log
```

---

## Next Steps

Once you approve this plan and answer the clarifying questions, I will:

1. Initialize the Tauri + React project
2. Set up the folder structure
3. Create SQLite migrations
4. Implement M0 (scaffold + basic UI)
5. Proceed milestone by milestone

**Ready to proceed?** Please answer the questions at the top of this document, and I'll begin implementation.
