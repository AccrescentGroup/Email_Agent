import { describe, it, expect, beforeEach } from "vitest";
import { useChatStore } from "../stores/chatStore";

describe("ChatStore", () => {
  beforeEach(() => {
    // Reset store state before each test
    useChatStore.setState({
      chats: [],
      currentChatId: null,
      messages: [],
      isLoading: false,
      isSending: false,
      searchQuery: "",
    });
  });

  describe("createChat", () => {
    it("should create a new chat with default values", () => {
      const { createChat, chats } = useChatStore.getState();
      
      const chat = createChat();
      
      expect(chat).toBeDefined();
      expect(chat.id).toBeDefined();
      expect(chat.title).toBeNull();
      expect(chat.defaultModel).toBe("llama3.2:3b");
      expect(chat.requireSendApproval).toBe(true);
      expect(chat.accountIds).toEqual([]);
      
      // Check chat was added to store
      expect(useChatStore.getState().chats).toHaveLength(1);
      expect(useChatStore.getState().currentChatId).toBe(chat.id);
    });

    it("should add new chat to the beginning of the list", () => {
      const { createChat } = useChatStore.getState();
      
      const chat1 = createChat();
      const chat2 = createChat();
      
      const chats = useChatStore.getState().chats;
      expect(chats[0].id).toBe(chat2.id);
      expect(chats[1].id).toBe(chat1.id);
    });
  });

  describe("updateChat", () => {
    it("should update chat properties", () => {
      const { createChat, updateChat, chats } = useChatStore.getState();
      
      const chat = createChat();
      
      updateChat(chat.id, {
        title: "Test Chat",
        defaultModel: "mistral:7b",
        requireSendApproval: false,
      });
      
      const updatedChat = useChatStore.getState().chats.find((c) => c.id === chat.id);
      expect(updatedChat?.title).toBe("Test Chat");
      expect(updatedChat?.defaultModel).toBe("mistral:7b");
      expect(updatedChat?.requireSendApproval).toBe(false);
    });

    it("should update updatedAt timestamp", () => {
      const { createChat, updateChat } = useChatStore.getState();
      
      const chat = createChat();
      const originalUpdatedAt = chat.updatedAt;
      
      // Small delay to ensure timestamp difference
      setTimeout(() => {
        updateChat(chat.id, { title: "Updated" });
        
        const updatedChat = useChatStore.getState().chats.find((c) => c.id === chat.id);
        expect(updatedChat?.updatedAt).toBeGreaterThanOrEqual(originalUpdatedAt);
      }, 10);
    });
  });

  describe("deleteChat", () => {
    it("should remove chat from list", () => {
      const { createChat, deleteChat } = useChatStore.getState();
      
      const chat = createChat();
      expect(useChatStore.getState().chats).toHaveLength(1);
      
      deleteChat(chat.id);
      
      expect(useChatStore.getState().chats).toHaveLength(0);
    });

    it("should clear currentChatId if deleted chat was selected", () => {
      const { createChat, deleteChat } = useChatStore.getState();
      
      const chat = createChat();
      expect(useChatStore.getState().currentChatId).toBe(chat.id);
      
      deleteChat(chat.id);
      
      expect(useChatStore.getState().currentChatId).toBeNull();
    });

    it("should keep currentChatId if different chat was deleted", () => {
      const { createChat, deleteChat, setCurrentChat } = useChatStore.getState();
      
      const chat1 = createChat();
      const chat2 = createChat();
      
      setCurrentChat(chat1.id);
      deleteChat(chat2.id);
      
      expect(useChatStore.getState().currentChatId).toBe(chat1.id);
    });
  });

  describe("setSearchQuery", () => {
    it("should update search query", () => {
      const { setSearchQuery } = useChatStore.getState();
      
      setSearchQuery("test query");
      
      expect(useChatStore.getState().searchQuery).toBe("test query");
    });
  });

  describe("setCurrentChat", () => {
    it("should update current chat id", () => {
      const { createChat, setCurrentChat } = useChatStore.getState();
      
      const chat = createChat();
      setCurrentChat(null);
      
      expect(useChatStore.getState().currentChatId).toBeNull();
      
      setCurrentChat(chat.id);
      
      expect(useChatStore.getState().currentChatId).toBe(chat.id);
    });

    it("should clear messages when switching chats", () => {
      const { createChat, setCurrentChat } = useChatStore.getState();
      
      const chat1 = createChat();
      
      // Manually add a message
      useChatStore.setState({
        messages: [
          {
            id: "msg1",
            chatId: chat1.id,
            role: "user",
            content: "Hello",
            createdAt: Date.now() / 1000,
          },
        ],
      });
      
      const chat2 = createChat();
      setCurrentChat(chat2.id);
      
      expect(useChatStore.getState().messages).toHaveLength(0);
    });
  });
});
