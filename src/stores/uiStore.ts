import { create } from "zustand";

interface UIState {
  // Modals
  isChatSettingsOpen: boolean;
  isAccountsModalOpen: boolean;
  isDraftPreviewOpen: boolean;
  isModelSelectorOpen: boolean;
  
  // Sidebar
  isSidebarCollapsed: boolean;
  
  // Draft state
  currentDraft: EmailDraft | null;
  
  // Actions
  openChatSettings: () => void;
  closeChatSettings: () => void;
  openAccountsModal: () => void;
  closeAccountsModal: () => void;
  openDraftPreview: (draft: EmailDraft) => void;
  closeDraftPreview: () => void;
  openModelSelector: () => void;
  closeModelSelector: () => void;
  toggleSidebar: () => void;
  setSidebarCollapsed: (collapsed: boolean) => void;
}

export interface EmailDraft {
  id: string;
  to: string[];
  cc: string[];
  bcc: string[];
  subject: string;
  body: string;
  signature?: string;
  fromAccountId: number;
}

export const useUIStore = create<UIState>((set) => ({
  isChatSettingsOpen: false,
  isAccountsModalOpen: false,
  isDraftPreviewOpen: false,
  isModelSelectorOpen: false,
  isSidebarCollapsed: false,
  currentDraft: null,

  openChatSettings: () => set({ isChatSettingsOpen: true }),
  closeChatSettings: () => set({ isChatSettingsOpen: false }),
  
  openAccountsModal: () => set({ isAccountsModalOpen: true }),
  closeAccountsModal: () => set({ isAccountsModalOpen: false }),
  
  openDraftPreview: (draft: EmailDraft) => set({ isDraftPreviewOpen: true, currentDraft: draft }),
  closeDraftPreview: () => set({ isDraftPreviewOpen: false, currentDraft: null }),
  
  openModelSelector: () => set({ isModelSelectorOpen: true }),
  closeModelSelector: () => set({ isModelSelectorOpen: false }),
  
  toggleSidebar: () => set((state) => ({ isSidebarCollapsed: !state.isSidebarCollapsed })),
  setSidebarCollapsed: (collapsed: boolean) => set({ isSidebarCollapsed: collapsed }),
}));
