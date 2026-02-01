import { create } from "zustand";
import { generateId } from "@/lib/utils";

export interface ChatMessage {
  id: string;
  chatId: string;
  role: "user" | "assistant" | "system";
  content: string;
  modelUsed?: string;
  citations?: Citation[];
  createdAt: number;
}

export interface Citation {
  id: string;
  subject: string;
  date: number;
  snippet: string;
  messageId: string;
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

interface ChatState {
  chats: Chat[];
  currentChatId: string | null;
  messages: ChatMessage[];
  isLoading: boolean;
  isSending: boolean;
  searchQuery: string;

  // Actions
  setCurrentChat: (chatId: string | null) => void;
  createChat: () => Chat;
  updateChat: (chatId: string, updates: Partial<Chat>) => void;
  deleteChat: (chatId: string) => void;
  setSearchQuery: (query: string) => void;
  
  // Messages
  sendMessage: (content: string) => Promise<void>;
  loadMessages: (chatId: string) => Promise<void>;
  clearMessages: () => void;
}

export const useChatStore = create<ChatState>((set, get) => ({
  chats: [],
  currentChatId: null,
  messages: [],
  isLoading: false,
  isSending: false,
  searchQuery: "",

  setCurrentChat: (chatId: string | null) => {
    set({ currentChatId: chatId, messages: [] });
    if (chatId) {
      get().loadMessages(chatId);
    }
  },

  createChat: () => {
    const newChat: Chat = {
      id: generateId(),
      userId: 1, // TODO: Get from auth store
      title: null,
      defaultModel: "llama3.2:3b",
      requireSendApproval: true,
      accountIds: [],
      signatureId: null,
      createdAt: Math.floor(Date.now() / 1000),
      updatedAt: Math.floor(Date.now() / 1000),
    };

    set((state) => ({
      chats: [newChat, ...state.chats],
      currentChatId: newChat.id,
      messages: [],
    }));

    return newChat;
  },

  updateChat: (chatId: string, updates: Partial<Chat>) => {
    set((state) => ({
      chats: state.chats.map((chat) =>
        chat.id === chatId
          ? { ...chat, ...updates, updatedAt: Math.floor(Date.now() / 1000) }
          : chat
      ),
    }));
  },

  deleteChat: (chatId: string) => {
    set((state) => ({
      chats: state.chats.filter((chat) => chat.id !== chatId),
      currentChatId: state.currentChatId === chatId ? null : state.currentChatId,
      messages: state.currentChatId === chatId ? [] : state.messages,
    }));
  },

  setSearchQuery: (query: string) => {
    set({ searchQuery: query });
  },

  sendMessage: async (content: string) => {
    const { currentChatId, chats } = get();
    if (!currentChatId) return;

    const userMessage: ChatMessage = {
      id: generateId(),
      chatId: currentChatId,
      role: "user",
      content,
      createdAt: Math.floor(Date.now() / 1000),
    };

    set((state) => ({
      messages: [...state.messages, userMessage],
      isSending: true,
    }));

    // Update chat title if it's the first message
    const chat = chats.find((c) => c.id === currentChatId);
    if (chat && !chat.title) {
      get().updateChat(currentChatId, {
        title: content.slice(0, 50) + (content.length > 50 ? "..." : ""),
      });
    }

    try {
      // TODO: Replace with actual Tauri command for RAG
      // const response = await invoke<string>("send_message", { chatId: currentChatId, content });
      
      // Mock response for UI development
      await new Promise((resolve) => setTimeout(resolve, 1000));
      
      const assistantMessage: ChatMessage = {
        id: generateId(),
        chatId: currentChatId,
        role: "assistant",
        content: "I'm MailAgent, your email assistant. I can help you search your emails, draft responses, and manage your inbox. How can I assist you today?",
        modelUsed: "llama3.2:3b",
        createdAt: Math.floor(Date.now() / 1000),
      };

      set((state) => ({
        messages: [...state.messages, assistantMessage],
        isSending: false,
      }));
    } catch (error) {
      console.error("Failed to send message:", error);
      set({ isSending: false });
    }
  },

  loadMessages: async (chatId: string) => {
    set({ isLoading: true });
    try {
      // TODO: Replace with actual Tauri command
      // const messages = await invoke<ChatMessage[]>("get_messages", { chatId });
      
      // Mock empty messages for new chats
      set({ messages: [], isLoading: false });
    } catch (error) {
      console.error("Failed to load messages:", error);
      set({ isLoading: false });
    }
  },

  clearMessages: () => {
    set({ messages: [] });
  },
}));
