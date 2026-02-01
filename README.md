# MailAgent

An AI-powered desktop email assistant that runs locally on macOS. Search, draft, and automate your emails with privacy-first AI using local LLMs.

## Features

- **ChatGPT-style UI**: Familiar chat interface with sidebar, chat history, and settings
- **Local AI**: Uses Ollama for local LLM inference - your data never leaves your device
- **Gmail Integration**: OAuth-based Gmail connection for reading and sending emails
- **RAG-powered Search**: Semantic search across your emails using LanceDB vector store
- **Email Drafting**: AI-assisted email composition with approval workflow
- **Automations**: Schedule automated responses and email workflows
- **Multi-user Support**: Password-protected user profiles with isolated data
- **Dark/Light Theme**: Beautiful UI with theme switching

## Prerequisites

Before running MailAgent, ensure you have the following installed:

### 1. System Requirements
- macOS 10.15 or later
- 8GB RAM minimum (16GB recommended for larger models)
- 10GB free disk space

### 2. Development Dependencies
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js (v18 or later)
brew install node

# Install Ollama
brew install ollama
```

### 3. Ollama Setup
Start Ollama and download the default model:
```bash
# Start Ollama service
ollama serve

# In a new terminal, download the default model
ollama pull llama3.2:3b

# (Optional) Download embedding model for RAG
ollama pull nomic-embed-text
```

### 4. Gmail API Setup (for email integration)
See [docs/SETUP.md](docs/SETUP.md) for detailed instructions on:
- Creating a Google Cloud project
- Enabling Gmail API
- Configuring OAuth credentials

## Installation

### From Source

1. Clone the repository:
```bash
git clone https://github.com/yourusername/mailagent.git
cd mailagent
```

2. Install dependencies:
```bash
npm install
```

3. Run in development mode:
```bash
npm run tauri dev
```

4. Build for production:
```bash
npm run tauri build
```

The built application will be in `src-tauri/target/release/bundle/`.

## Usage

### First Launch

1. **Start Ollama**: Make sure Ollama is running (`ollama serve`)
2. **Create Account**: Click "Create account" and set up your username/password
3. **Connect Gmail**: Go to Accounts and click "Connect Gmail"
4. **Start Chatting**: Create a new chat and ask questions about your emails

### Chat Commands

Ask natural language questions like:
- "Find emails from John about the project deadline"
- "What did Sarah say about the meeting?"
- "Draft a follow-up email to Mike about the proposal"
- "Show me unread emails from this week"

### Automations

Create automated workflows:
1. Go to Automations page
2. Click "New Automation"
3. Set schedule (e.g., "Every hour")
4. Write your prompt (e.g., "Reply to customer inquiries with helpful information")
5. Test with dry-run before enabling

## Architecture

```
MailAgent/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── stores/            # Zustand state stores
│   └── styles/            # CSS and theme
├── src-tauri/             # Rust backend
│   └── src/
│       ├── commands/      # Tauri command handlers
│       ├── db/            # SQLite database layer
│       ├── models/        # LLM provider abstraction
│       └── storage/       # File storage utilities
└── docs/                  # Documentation
```

## Data Storage

All data is stored locally:
```
~/Library/Application Support/MailAgent/
├── mailagent.sqlite       # Global user database
└── users/
    └── {user_id}/
        ├── db.sqlite      # User's data
        ├── vectors/       # LanceDB vector store
        ├── emails/        # Email bodies and attachments
        └── logs/          # Automation logs
```

## Security

- **Password Protection**: User passwords are hashed with Argon2
- **Encrypted Tokens**: OAuth tokens are encrypted with AES-256-GCM
- **Local Data**: All data stays on your device
- **Approval Gates**: Email sending requires explicit approval by default

## Development

### Project Structure

- `src/` - React/TypeScript frontend with shadcn/ui components
- `src-tauri/` - Rust backend with Tauri framework
- `docs/` - Documentation and setup guides

### Running Tests

```bash
# Frontend tests
npm run test

# Rust tests
cd src-tauri && cargo test
```

### Technology Stack

**Frontend:**
- React 18 + TypeScript
- Tailwind CSS + shadcn/ui
- Zustand for state management
- Vite for bundling

**Backend:**
- Rust + Tauri
- SQLite with sqlx
- LanceDB for vector storage
- Ollama for local LLM

## Troubleshooting

### "Ollama not available"
Make sure Ollama is running:
```bash
ollama serve
```

### "Model not found"
Download the required model:
```bash
ollama pull llama3.2:3b
```

### Build errors
Ensure all prerequisites are installed:
```bash
rustc --version  # Should be 1.70+
node --version   # Should be 18+
```

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- [Tauri](https://tauri.app/) - Desktop app framework
- [Ollama](https://ollama.ai/) - Local LLM runtime
- [LanceDB](https://lancedb.com/) - Vector database
- [shadcn/ui](https://ui.shadcn.com/) - UI components
