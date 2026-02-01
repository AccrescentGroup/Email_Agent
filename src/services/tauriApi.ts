import { invoke } from "@tauri-apps/api/tauri";

// ============ Types ============

export interface User {
  id: number;
  name: string;
  createdAt: number;
}

export interface Chat {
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

export interface ChatMessage {
  id: string;
  chatId: string;
  role: "user" | "assistant" | "system";
  content: string;
  modelUsed: string | null;
  citations: Citation[];
  createdAt: number;
}

export interface Citation {
  id: string;
  subject: string;
  date: number;
  snippet: string;
  messageId: string;
}

export interface Account {
  id: number;
  email: string;
  provider: string;
  status: string;
  lastSync: number | null;
  emailCount: number;
}

export interface Automation {
  id: string;
  name: string;
  enabled: boolean;
  schedule: string | null;
  prompt: string;
  lastRun: number | null;
  status: string;
}

export interface Model {
  id: string;
  name: string;
  size: string;
  downloaded: boolean;
}

export interface ModelStatus {
  ollamaAvailable: boolean;
  models: Model[];
}

export interface SearchResult {
  messageId: string;
  subject: string;
  date: number;
  snippet: string;
  score: number;
  accountId: number;
}

export interface SearchResponse {
  results: SearchResult[];
  citations: Citation[];
  context: string;
}

export interface IndexingStatus {
  accountId: number;
  totalEmails: number;
  indexedEmails: number;
  status: string;
}

export interface UserSettings {
  defaultModel?: string;
  storagePath?: string;
  autoSyncInterval?: number;
  notificationsEnabled?: boolean;
}

// ============ User API ============

export const userApi = {
  listUsers: () => invoke<User[]>("list_users"),
  
  createUser: (name: string, password: string) =>
    invoke<User>("create_user", { name, password }),
  
  login: (name: string, password: string) =>
    invoke<User>("login", { name, password }),
  
  logout: () => invoke<void>("logout"),
  
  getCurrentUser: () => invoke<User | null>("get_current_user"),
};

// ============ Chat API ============

export const chatApi = {
  listChats: () => invoke<Chat[]>("list_chats"),
  
  createChat: (input: {
    title?: string;
    defaultModel?: string;
    accountIds?: number[];
  }) => invoke<Chat>("create_chat", { input }),
  
  updateChat: (chatId: string, input: {
    title?: string;
    defaultModel?: string;
    requireSendApproval?: boolean;
    accountIds?: number[];
    signatureId?: number;
  }) => invoke<Chat>("update_chat", { chatId, input }),
  
  deleteChat: (chatId: string) =>
    invoke<void>("delete_chat", { chatId }),
  
  getChat: (chatId: string) =>
    invoke<Chat>("get_chat", { chatId }),
};

// ============ Message API ============

export const messageApi = {
  listMessages: (chatId: string) =>
    invoke<ChatMessage[]>("list_messages", { chatId }),
  
  sendMessage: (chatId: string, input: {
    content: string;
    model?: string;
  }) => invoke<ChatMessage>("send_message", { chatId, input }),
};

// ============ Account API ============

export const accountApi = {
  listAccounts: () => invoke<Account[]>("list_accounts"),
  
  deleteAccount: (accountId: number) =>
    invoke<void>("delete_account", { accountId }),
  
  syncAccount: (accountId: number) =>
    invoke<void>("sync_account", { accountId }),
  
  connectGmail: () => invoke<string>("connect_gmail"),
};

// ============ Model API ============

export const modelApi = {
  listModels: () => invoke<Model[]>("list_models"),
  
  getModelStatus: () => invoke<ModelStatus>("get_model_status"),
  
  downloadModel: (modelId: string) =>
    invoke<void>("download_model", { modelId }),
};

// ============ Automation API ============

export const automationApi = {
  listAutomations: () => invoke<Automation[]>("list_automations"),
  
  createAutomation: (input: {
    name: string;
    schedule?: string;
    accounts: number[];
    prompt: string;
    examples?: string[];
  }) => invoke<Automation>("create_automation", { input }),
  
  updateAutomation: (automationId: string, input: {
    name?: string;
    enabled?: boolean;
    schedule?: string;
    accounts?: number[];
    prompt?: string;
    requireSendApproval?: boolean;
  }) => invoke<Automation>("update_automation", { automationId, input }),
  
  deleteAutomation: (automationId: string) =>
    invoke<void>("delete_automation", { automationId }),
  
  runAutomation: (automationId: string, dryRun: boolean) =>
    invoke<string>("run_automation", { automationId, dryRun }),
};

// ============ Indexing API ============

export const indexingApi = {
  indexAccount: (accountId: number) =>
    invoke<IndexingStatus>("index_account", { accountId }),
  
  getIndexingStatus: (accountId: number) =>
    invoke<IndexingStatus>("get_indexing_status", { accountId }),
  
  resetIndex: (accountId: number) =>
    invoke<void>("reset_index", { accountId }),
};

// ============ Retrieval API ============

export const retrievalApi = {
  searchEmails: (query: {
    query: string;
    accountIds: number[];
    limit?: number;
  }) => invoke<SearchResponse>("search_emails", { query }),
  
  getEmailContext: (messageId: string) =>
    invoke<string>("get_email_context", { messageId }),
};

// ============ Settings API ============

export const settingsApi = {
  getSettings: () => invoke<UserSettings>("get_settings"),
  
  updateSettings: (settings: UserSettings) =>
    invoke<void>("update_settings", { settings }),
};
