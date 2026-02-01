import { useEffect, useRef } from "react";
import { useParams, useNavigate } from "react-router-dom";
import { Settings, Mail } from "lucide-react";
import { Button } from "@/components/ui/button";
import { MessageList } from "./MessageList";
import { InputArea } from "./InputArea";
import { ChatSettingsModal } from "@/components/ChatSettings/ChatSettingsModal";
import { useChatStore } from "@/stores/chatStore";
import { useUIStore } from "@/stores/uiStore";

export function ChatView() {
  const { chatId } = useParams();
  const navigate = useNavigate();
  const { chats, currentChatId, setCurrentChat, createChat } = useChatStore();
  const { openChatSettings, isChatSettingsOpen, closeChatSettings } = useUIStore();
  const messagesEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (chatId && chatId !== currentChatId) {
      setCurrentChat(chatId);
    } else if (!chatId && !currentChatId) {
      // No chat selected, show welcome screen
    }
  }, [chatId, currentChatId, setCurrentChat]);

  const currentChat = chats.find((c) => c.id === currentChatId);

  const handleNewChat = () => {
    const chat = createChat();
    navigate(`/chat/${chat.id}`);
  };

  // Welcome screen when no chat is selected
  if (!currentChatId) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-8 text-center">
        <div className="max-w-md space-y-6">
          <div className="h-20 w-20 rounded-2xl bg-primary/10 flex items-center justify-center mx-auto">
            <Mail className="h-10 w-10 text-primary" />
          </div>
          <div className="space-y-2">
            <h1 className="text-3xl font-bold">Welcome to MailAgent</h1>
            <p className="text-muted-foreground text-lg">
              Your AI-powered email assistant. Search your emails, draft responses,
              and automate your workflow.
            </p>
          </div>
          <div className="flex flex-col gap-3 max-w-xs mx-auto">
            <Button onClick={handleNewChat} size="lg" className="w-full">
              Start a new chat
            </Button>
            <Button variant="outline" size="lg" className="w-full" onClick={() => navigate("/accounts")}>
              Connect email account
            </Button>
          </div>
          <div className="pt-8 space-y-4">
            <p className="text-sm text-muted-foreground">Try asking:</p>
            <div className="flex flex-wrap gap-2 justify-center">
              {[
                "Find emails from John about the project",
                "Draft a follow-up email",
                "What did Sarah say about the meeting?",
                "Show me unread emails from this week",
              ].map((suggestion) => (
                <button
                  key={suggestion}
                  onClick={handleNewChat}
                  className="px-3 py-2 text-sm rounded-lg bg-secondary hover:bg-secondary/80 transition-colors"
                >
                  {suggestion}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="flex-1 flex flex-col h-full">
      {/* Chat Header */}
      <header className="flex items-center justify-between px-6 py-4 border-b bg-background/95 backdrop-blur supports-[backdrop-filter]:bg-background/60">
        <div className="flex-1 min-w-0">
          <h2 className="text-lg font-semibold truncate">
            {currentChat?.title || "New Chat"}
          </h2>
          <p className="text-sm text-muted-foreground">
            {currentChat?.accountIds.length
              ? `${currentChat.accountIds.length} account(s) connected`
              : "No accounts selected"}
          </p>
        </div>
        <Button variant="ghost" size="icon" onClick={openChatSettings}>
          <Settings className="h-5 w-5" />
        </Button>
      </header>

      {/* Messages */}
      <div className="flex-1 overflow-hidden">
        <MessageList />
        <div ref={messagesEndRef} />
      </div>

      {/* Input */}
      <InputArea />

      {/* Settings Modal */}
      <ChatSettingsModal
        open={isChatSettingsOpen}
        onOpenChange={(open) => {
          if (!open) closeChatSettings();
        }}
        chat={currentChat}
      />
    </div>
  );
}
