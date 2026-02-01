import { create } from "zustand";
import { persist } from "zustand/middleware";

export interface User {
  id: number;
  name: string;
  createdAt: number;
}

interface AuthState {
  user: User | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;
  
  // Actions
  login: (name: string, password: string) => Promise<boolean>;
  register: (name: string, password: string) => Promise<boolean>;
  logout: () => void;
  checkSession: () => Promise<void>;
  clearError: () => void;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      user: null,
      isAuthenticated: false,
      isLoading: false,
      error: null,

      login: async (name: string, password: string) => {
        set({ isLoading: true, error: null });
        try {
          // TODO: Replace with actual Tauri command
          // const user = await invoke<User>("login", { name, password });
          
          // Mock login for UI development
          const mockUser: User = {
            id: 1,
            name,
            createdAt: Math.floor(Date.now() / 1000),
          };
          
          set({ user: mockUser, isAuthenticated: true, isLoading: false });
          return true;
        } catch (error) {
          set({ 
            error: error instanceof Error ? error.message : "Login failed", 
            isLoading: false 
          });
          return false;
        }
      },

      register: async (name: string, password: string) => {
        set({ isLoading: true, error: null });
        try {
          // TODO: Replace with actual Tauri command
          // const user = await invoke<User>("register", { name, password });
          
          // Mock registration for UI development
          const mockUser: User = {
            id: 1,
            name,
            createdAt: Math.floor(Date.now() / 1000),
          };
          
          set({ user: mockUser, isAuthenticated: true, isLoading: false });
          return true;
        } catch (error) {
          set({ 
            error: error instanceof Error ? error.message : "Registration failed", 
            isLoading: false 
          });
          return false;
        }
      },

      logout: () => {
        set({ user: null, isAuthenticated: false, error: null });
      },

      checkSession: async () => {
        // TODO: Replace with actual session check
        const state = get();
        if (state.user) {
          set({ isAuthenticated: true });
        }
      },

      clearError: () => {
        set({ error: null });
      },
    }),
    {
      name: "mailagent-auth",
      partialize: (state) => ({ user: state.user }),
    }
  )
);
