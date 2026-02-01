import { useEffect } from "react";
import { BrowserRouter, Routes, Route, Navigate } from "react-router-dom";
import { useAuthStore } from "./stores/authStore";
import { useThemeStore } from "./stores/themeStore";
import { LoginScreen } from "./components/Login/LoginScreen";
import { MainLayout } from "./components/Layout/MainLayout";
import { ChatView } from "./components/Chat/ChatView";
import { AutomationsPage } from "./components/Automations/AutomationsPage";
import { AccountsPage } from "./components/Accounts/AccountsPage";
import { SettingsPage } from "./components/Settings/SettingsPage";
import { Toaster } from "./components/ui/toaster";

function App() {
  const { isAuthenticated, checkSession } = useAuthStore();
  const { theme } = useThemeStore();

  useEffect(() => {
    // Apply theme class to document
    document.documentElement.classList.remove("light", "dark");
    document.documentElement.classList.add(theme);
  }, [theme]);

  useEffect(() => {
    // Check for existing session on mount
    checkSession();
  }, [checkSession]);

  return (
    <BrowserRouter>
      <div className="h-screen w-screen overflow-hidden transition-theme">
        <Routes>
          {!isAuthenticated ? (
            <>
              <Route path="/login" element={<LoginScreen />} />
              <Route path="*" element={<Navigate to="/login" replace />} />
            </>
          ) : (
            <Route element={<MainLayout />}>
              <Route path="/" element={<Navigate to="/chat" replace />} />
              <Route path="/chat" element={<ChatView />} />
              <Route path="/chat/:chatId" element={<ChatView />} />
              <Route path="/automations" element={<AutomationsPage />} />
              <Route path="/accounts" element={<AccountsPage />} />
              <Route path="/settings" element={<SettingsPage />} />
              <Route path="*" element={<Navigate to="/chat" replace />} />
            </Route>
          )}
        </Routes>
        <Toaster />
      </div>
    </BrowserRouter>
  );
}

export default App;
