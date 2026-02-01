# MailAgent API Reference

This document describes the Tauri IPC commands available in MailAgent.

## User Management

### `list_users`
Lists all registered users.

**Returns:** `Vec<UserInfo>`

```typescript
interface UserInfo {
  id: number;
  name: string;
}
```

### `create_user`
Creates a new user account.

**Parameters:**
- `name: string` - Username
- `password: string` - Password (min 6 characters)

**Returns:** `UserResponse`

### `login`
Authenticates a user and starts a session.

**Parameters:**
- `name: string` - Username
- `password: string` - Password

**Returns:** `UserResponse`

```typescript
interface UserResponse {
  id: number;
  name: string;
  createdAt: number;
}
```

### `logout`
Ends the current session.

**Returns:** `void`

### `get_current_user`
Gets the currently logged-in user.

**Returns:** `UserResponse | null`

---

## Chat Management

### `list_chats`
Lists all chats for the current user.

**Returns:** `Vec<ChatResponse>`

### `create_chat`
Creates a new chat.

**Parameters:**
```typescript
interface CreateChatInput {
  title?: string;
  defaultModel?: string;
  accountIds?: number[];
}
```

**Returns:** `ChatResponse`

### `update_chat`
Updates an existing chat.

**Parameters:**
- `chatId: string`
- `input: UpdateChatInput`

```typescript
interface UpdateChatInput {
  title?: string;
  defaultModel?: string;
  requireSendApproval?: boolean;
  accountIds?: number[];
  signatureId?: number;
}
```

**Returns:** `ChatResponse`

### `delete_chat`
Deletes a chat.

**Parameters:**
- `chatId: string`

**Returns:** `void`

### `get_chat`
Gets a specific chat.

**Parameters:**
- `chatId: string`

**Returns:** `ChatResponse`

```typescript
interface ChatResponse {
  id: string;
  userId: number;
  title: string | null;
  defaultModel: string;
  requireSendApproval: boolean;
  accountIds: number[];
  signatureId: number | null;
  createdAt: number;
  updatedAt: number;
}
```

---

## Messages

### `list_messages`
Lists messages in a chat.

**Parameters:**
- `chatId: string`

**Returns:** `Vec<MessageResponse>`

### `send_message`
Sends a message in a chat.

**Parameters:**
- `chatId: string`
- `input: SendMessageInput`

```typescript
interface SendMessageInput {
  content: string;
  model?: string;
}
```

**Returns:** `MessageResponse`

```typescript
interface MessageResponse {
  id: string;
  chatId: string;
  role: "user" | "assistant" | "system";
  content: string;
  modelUsed: string | null;
  citations: Citation[];
  createdAt: number;
}

interface Citation {
  id: string;
  subject: string;
  date: number;
  snippet: string;
  messageId: string;
}
```

---

## Accounts

### `list_accounts`
Lists connected email accounts.

**Returns:** `Vec<AccountResponse>`

```typescript
interface AccountResponse {
  id: number;
  email: string;
  provider: string;
  status: string;
  lastSync: number | null;
  emailCount: number;
}
```

### `delete_account`
Removes an email account and its data.

**Parameters:**
- `accountId: number`

**Returns:** `void`

### `sync_account`
Triggers email sync for an account.

**Parameters:**
- `accountId: number`

**Returns:** `void`

---

## Indexing

### `index_account`
Starts indexing emails for an account.

**Parameters:**
- `accountId: number`

**Returns:** `IndexingStatus`

### `get_indexing_status`
Gets indexing progress for an account.

**Parameters:**
- `accountId: number`

**Returns:** `IndexingStatus`

```typescript
interface IndexingStatus {
  accountId: number;
  totalEmails: number;
  indexedEmails: number;
  status: string;
}
```

### `reset_index`
Clears indexed data for an account.

**Parameters:**
- `accountId: number`

**Returns:** `void`

---

## Retrieval

### `search_emails`
Performs semantic search across emails.

**Parameters:**
```typescript
interface SearchQuery {
  query: string;
  accountIds: number[];
  limit?: number;
}
```

**Returns:** `SearchResponse`

```typescript
interface SearchResponse {
  results: SearchResult[];
  citations: Citation[];
  context: string;
}

interface SearchResult {
  messageId: string;
  subject: string;
  date: number;
  snippet: string;
  score: number;
  accountId: number;
}
```

### `get_email_context`
Gets full context for an email.

**Parameters:**
- `messageId: string`

**Returns:** `string`

---

## Models

### `list_models`
Lists available LLM models.

**Returns:** `Vec<Model>`

```typescript
interface Model {
  id: string;
  name: string;
  size: string;
  downloaded: boolean;
}
```

### `get_model_status`
Gets Ollama status and models.

**Returns:** `ModelStatus`

```typescript
interface ModelStatus {
  ollamaAvailable: boolean;
  models: Model[];
}
```

### `download_model`
Downloads a model via Ollama.

**Parameters:**
- `modelId: string`

**Returns:** `void`

---

## Automations

### `list_automations`
Lists all automations.

**Returns:** `Vec<AutomationResponse>`

### `create_automation`
Creates a new automation.

**Parameters:**
```typescript
interface CreateAutomationInput {
  name: string;
  schedule?: string;
  accounts: number[];
  prompt: string;
  examples?: string[];
}
```

**Returns:** `AutomationResponse`

### `update_automation`
Updates an automation.

**Parameters:**
- `automationId: string`
- `input: UpdateAutomationInput`

**Returns:** `AutomationResponse`

### `delete_automation`
Deletes an automation.

**Parameters:**
- `automationId: string`

**Returns:** `void`

### `run_automation`
Runs an automation.

**Parameters:**
- `automationId: string`
- `dryRun: boolean`

**Returns:** `string` (run ID)

```typescript
interface AutomationResponse {
  id: string;
  name: string;
  enabled: boolean;
  schedule: string | null;
  prompt: string;
  lastRun: number | null;
  status: string;
}
```

---

## Memory

### `record_feedback`
Records user feedback on a message.

**Parameters:**
```typescript
interface FeedbackInput {
  messageId: string;
  feedback: string;
  chatId?: string;
}
```

**Returns:** `void`

### `get_user_style`
Gets user-level style preferences.

**Returns:** `StyleMemoryData`

### `get_chat_style`
Gets chat-level style preferences.

**Parameters:**
- `chatId: string`

**Returns:** `StyleMemoryData`

```typescript
interface StyleMemoryData {
  preferences: StylePreferences;
  feedbackHistory: FeedbackEntry[];
}

interface StylePreferences {
  tone?: string;
  length?: string;
  format?: string;
  directness?: string;
}
```

---

## Settings

### `get_settings`
Gets user settings.

**Returns:** `UserSettings`

### `update_settings`
Updates user settings.

**Parameters:**
- `settings: UserSettings`

```typescript
interface UserSettings {
  defaultModel?: string;
  storagePath?: string;
  autoSyncInterval?: number;
  notificationsEnabled?: boolean;
}
```

**Returns:** `void`

---

## Error Handling

All commands may throw errors. The frontend should catch and display them appropriately:

```typescript
try {
  const result = await invoke("command_name", { param: value });
} catch (error) {
  console.error("Command failed:", error);
  toast({
    title: "Error",
    description: error as string,
    variant: "destructive",
  });
}
```
