# MailAgent Setup Guide

This guide covers the complete setup process for MailAgent, including Gmail API configuration and Ollama installation.

## Prerequisites

### macOS Requirements
- macOS 10.15 (Catalina) or later
- 8GB RAM minimum (16GB recommended)
- 10GB free disk space

### Development Tools

1. **Install Xcode Command Line Tools**
```bash
xcode-select --install
```

2. **Install Homebrew** (if not already installed)
```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

3. **Install Node.js**
```bash
brew install node
```

4. **Install Rust**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

## Ollama Setup

Ollama provides local LLM inference for MailAgent.

### Installation

```bash
brew install ollama
```

### Start Ollama Service

```bash
ollama serve
```

Keep this running in a terminal or run as a background service.

### Download Models

**Default Model (Required)**
```bash
ollama pull llama3.2:3b
```

**Embedding Model (Required for RAG)**
```bash
ollama pull nomic-embed-text
```

**Optional Models**
```bash
# Smaller, faster
ollama pull llama3.2:1b

# Larger, more capable
ollama pull llama3:8b
ollama pull mistral:7b
```

### Verify Installation

```bash
# Check available models
ollama list

# Test generation
ollama run llama3.2:3b "Hello, world!"
```

## Gmail API Setup

To connect Gmail accounts, you need to set up OAuth credentials in Google Cloud Console.

### Step 1: Create Google Cloud Project

1. Go to [Google Cloud Console](https://console.cloud.google.com/)
2. Click "Select a project" → "New Project"
3. Name: `MailAgent` (or your preferred name)
4. Click "Create"

### Step 2: Enable Gmail API

1. In the Cloud Console, go to "APIs & Services" → "Library"
2. Search for "Gmail API"
3. Click on "Gmail API" → "Enable"

### Step 3: Configure OAuth Consent Screen

1. Go to "APIs & Services" → "OAuth consent screen"
2. Select "External" user type → "Create"
3. Fill in the required fields:
   - App name: `MailAgent`
   - User support email: Your email
   - Developer contact: Your email
4. Click "Save and Continue"
5. Scopes: Click "Add or Remove Scopes"
   - Add: `https://www.googleapis.com/auth/gmail.readonly`
   - Add: `https://www.googleapis.com/auth/gmail.send`
   - Add: `https://www.googleapis.com/auth/gmail.modify`
6. Click "Save and Continue"
7. Test users: Add your Gmail address for testing
8. Click "Save and Continue"

### Step 4: Create OAuth Credentials

1. Go to "APIs & Services" → "Credentials"
2. Click "Create Credentials" → "OAuth client ID"
3. Application type: "Desktop app"
4. Name: `MailAgent Desktop`
5. Click "Create"
6. Download the JSON file
7. Save it as `client_secret.json` in the MailAgent config directory

### Step 5: Configure MailAgent

Create the config directory and place your credentials:

```bash
mkdir -p ~/Library/Application\ Support/MailAgent/config
# Copy your downloaded client_secret.json to this directory
cp ~/Downloads/client_secret_*.json ~/Library/Application\ Support/MailAgent/config/client_secret.json
```

### OAuth Flow

When you click "Connect Gmail" in MailAgent:
1. A browser window opens with Google's OAuth consent
2. Sign in with your Gmail account
3. Grant the requested permissions
4. The browser redirects back to MailAgent
5. Your account is now connected

### Troubleshooting OAuth

**"Access blocked: This app's request is invalid"**
- Make sure you've added your email as a test user
- Verify the scopes are correctly configured

**"redirect_uri_mismatch"**
- Check that the redirect URI matches what's configured in Cloud Console
- For desktop apps, this is typically `http://localhost:PORT`

## Running MailAgent

### Development Mode

```bash
# Install dependencies
cd mailagent
npm install

# Start development server
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
```

The built app will be in:
- `src-tauri/target/release/bundle/macos/MailAgent.app`
- `src-tauri/target/release/bundle/dmg/MailAgent_0.1.0_*.dmg`

## First-Time User Setup

1. **Launch MailAgent**
   - The login screen appears

2. **Create Account**
   - Click "Create account"
   - Enter username and password (min 6 characters)
   - Click "Create account"

3. **Connect Gmail (Optional)**
   - Go to Accounts page
   - Click "Connect Gmail"
   - Complete OAuth flow
   - Wait for initial sync

4. **Configure Default Model**
   - Go to Settings
   - Select your preferred model
   - Download additional models if needed

5. **Start Chatting**
   - Create a new chat
   - Ask questions about your emails

## Data Storage

All data is stored locally:

```
~/Library/Application Support/MailAgent/
├── mailagent.sqlite           # User accounts (global)
├── config/
│   └── client_secret.json     # Google OAuth credentials
└── users/
    └── {user_id}/
        ├── db.sqlite          # User's emails, chats, settings
        ├── vectors/           # LanceDB vector embeddings
        │   └── email_index.lance
        ├── emails/            # Email bodies and attachments
        │   └── {email_id}/
        │       ├── body.txt
        │       └── attachments/
        ├── extracted/         # Extracted text from attachments
        └── logs/              # Automation run logs
```

## Resetting Data

### Reset Single User
Delete the user's directory:
```bash
rm -rf ~/Library/Application\ Support/MailAgent/users/{user_id}
```

### Reset All Data
Delete the entire application data:
```bash
rm -rf ~/Library/Application\ Support/MailAgent
```

## Security Notes

- **Passwords** are hashed with Argon2 (memory-hard algorithm)
- **OAuth tokens** are encrypted with AES-256-GCM
- **Data isolation**: Each user has separate database and files
- **Local processing**: No data is sent to external servers (except Gmail API)

## Support

If you encounter issues:
1. Check the Troubleshooting section in README
2. Review logs in `~/Library/Application Support/MailAgent/logs/`
3. Open an issue on GitHub with:
   - macOS version
   - Error messages
   - Steps to reproduce
