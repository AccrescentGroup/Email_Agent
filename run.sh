#!/bin/bash

# MailAgent - Run Script
# This script sets up and runs the MailAgent desktop application

set -e  # Exit on error

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Detect if we're already in the Email_Agent directory or in the parent
if [ -f "${SCRIPT_DIR}/package.json" ] && [ -d "${SCRIPT_DIR}/src-tauri" ]; then
    # We're already in the Email_Agent directory
    APP_DIR="${SCRIPT_DIR}"
elif [ -d "${SCRIPT_DIR}/Email_Agent" ]; then
    # We're in the parent directory
    APP_DIR="${SCRIPT_DIR}/Email_Agent"
else
    echo "❌ Error: Cannot find Email_Agent directory"
    echo "   Script location: ${SCRIPT_DIR}"
    exit 1
fi

echo "🚀 MailAgent - Starting setup and run..."
echo "=========================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to check if command exists
check_command() {
    if ! command -v $1 &> /dev/null; then
        echo -e "${RED}❌ $1 is not installed${NC}"
        return 1
    else
        echo -e "${GREEN}✅ $1 is installed${NC}"
        return 0
    fi
}

# Function to check version
check_version() {
    local cmd=$1
    local min_version=$2
    local current_version=$(eval "$cmd --version 2>&1 | head -1")
    echo "   Version: $current_version"
}

# Check prerequisites
echo ""
echo "📋 Checking prerequisites..."
echo "----------------------------"

MISSING_DEPS=0

# Check Node.js
if ! check_command node; then
    echo "   Install Node.js from: https://nodejs.org/"
    MISSING_DEPS=1
else
    check_version "node" "18.0.0"
fi

# Check npm
if ! check_command npm; then
    echo "   npm should come with Node.js"
    MISSING_DEPS=1
else
    check_version "npm" "9.0.0"
fi

# Check Rust
if ! check_command rustc; then
    echo "   Install Rust from: https://rustup.rs/"
    echo "   Run: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    MISSING_DEPS=1
else
    check_version "rustc" "1.70.0"
fi

# Check Cargo
if ! check_command cargo; then
    echo "   Cargo should come with Rust"
    MISSING_DEPS=1
else
    check_version "cargo" "1.70.0"
fi

# Check Ollama (optional but recommended)
if ! check_command ollama; then
    echo -e "${YELLOW}⚠️  Ollama is not installed (optional but recommended)${NC}"
    echo "   Install from: https://ollama.ai/"
    echo "   Or run: brew install ollama"
else
    check_version "ollama" "0.1.0"
    # Check if Ollama is running
    if curl -s http://localhost:11434 > /dev/null 2>&1; then
        echo -e "${GREEN}   ✅ Ollama server is running${NC}"
    else
        echo -e "${YELLOW}   ⚠️  Ollama server is not running${NC}"
        echo "   Starting Ollama in background..."
        ollama serve > /dev/null 2>&1 &
        sleep 2
        if curl -s http://localhost:11434 > /dev/null 2>&1; then
            echo -e "${GREEN}   ✅ Ollama server started${NC}"
        else
            echo -e "${YELLOW}   ⚠️  Could not start Ollama automatically${NC}"
            echo "   Please start it manually: ollama serve"
        fi
    fi
fi

# Check protobuf compiler (required for LanceDB)
if ! check_command protoc; then
    echo -e "${YELLOW}⚠️  protoc is not installed (required for LanceDB)${NC}"
    echo "   Installing via Homebrew..."
    if command -v brew &> /dev/null; then
        brew install protobuf
    else
        echo "   Please install Homebrew first: https://brew.sh/"
        echo "   Then run: brew install protobuf"
        MISSING_DEPS=1
    fi
fi

if [ $MISSING_DEPS -eq 1 ]; then
    echo ""
    echo -e "${RED}❌ Missing required dependencies. Please install them and try again.${NC}"
    exit 1
fi

# Navigate to app directory
cd "$APP_DIR"

# Check if node_modules exists
if [ ! -d "node_modules" ]; then
    echo ""
    echo "📦 Installing Node.js dependencies..."
    echo "--------------------------------------"
    npm install
else
    echo ""
    echo "✅ Node.js dependencies already installed"
fi

# Check if Rust dependencies are built (check for target directory)
if [ ! -d "src-tauri/target" ] || [ ! -f "src-tauri/target/debug/mailagent" ]; then
    echo ""
    echo "🔨 Building Rust dependencies (this may take a while on first run)..."
    echo "----------------------------------------------------------------------"
    echo "   This will download and compile ~724 Rust crates."
    echo "   Please be patient, it may take 5-15 minutes..."
    cd src-tauri
    cargo build
    cd ..
else
    echo ""
    echo "✅ Rust dependencies already built"
fi

# Check for Gmail OAuth credentials
echo ""
echo "🔐 Checking Gmail OAuth configuration..."
echo "----------------------------------------"

CONFIG_DIR="$HOME/Library/Application Support/MailAgent/config"
CLIENT_SECRET="$CONFIG_DIR/client_secret.json"
OAUTH_CONFIG="$CONFIG_DIR/../oauth_config.json"

if [ -f "$CLIENT_SECRET" ]; then
    echo -e "${GREEN}✅ Found client_secret.json${NC}"
elif [ -f "$OAUTH_CONFIG" ]; then
    echo -e "${GREEN}✅ Found oauth_config.json${NC}"
elif [ ! -z "$GMAIL_CLIENT_ID" ] && [ ! -z "$GMAIL_CLIENT_SECRET" ]; then
    echo -e "${GREEN}✅ Found Gmail OAuth credentials in environment variables${NC}"
else
    echo -e "${YELLOW}⚠️  Gmail OAuth credentials not configured${NC}"
    echo "   To set up Gmail OAuth:"
    echo "   1. Get credentials from Google Cloud Console"
    echo "   2. Save as: $CLIENT_SECRET"
    echo "   3. Or set environment variables: GMAIL_CLIENT_ID and GMAIL_CLIENT_SECRET"
    echo "   See docs/SETUP.md for detailed instructions"
    echo "   Continuing without Gmail OAuth..."
fi

# Check if Ollama has a model downloaded
if command -v ollama &> /dev/null; then
    if curl -s http://localhost:11434 > /dev/null 2>&1; then
        echo ""
        echo "🤖 Checking Ollama models..."
        echo "----------------------------"
        MODELS=$(ollama list 2>/dev/null | grep -v "NAME" | awk '{print $1}' || echo "")
        if [ -z "$MODELS" ]; then
            echo -e "${YELLOW}⚠️  No Ollama models found${NC}"
            echo "   Downloading llama3.2:3b (recommended for development)..."
            ollama pull llama3.2:3b || echo -e "${YELLOW}   ⚠️  Could not download model automatically${NC}"
        else
            echo -e "${GREEN}✅ Found Ollama models:${NC}"
            echo "$MODELS" | sed 's/^/   - /'
        fi
    fi
fi

# Kill any existing processes on port 1420
echo ""
echo "🧹 Cleaning up..."
echo "-----------------"
if lsof -ti:1420 > /dev/null 2>&1; then
    echo "   Killing process on port 1420..."
    kill -9 $(lsof -ti:1420) 2>/dev/null || true
    sleep 1
fi

# Run the app
echo ""
echo "🚀 Starting MailAgent..."
echo "========================"
echo ""
echo "The app will open in a new window."
echo "Press Ctrl+C to stop the application."
echo ""

cd "$APP_DIR"
npm run tauri dev
