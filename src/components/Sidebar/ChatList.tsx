import { useNavigate, useParams } from "react-router-dom";
import { MessageSquare, Trash2, MoreVertical, Settings } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useChatStore } from "@/stores/chatStore";
import { useUIStore } from "@/stores/uiStore";
import { cn, formatDate, truncate } from "@/lib/utils";

export function ChatList() {
  const navigate = useNavigate();
  const { chatId } = useParams();
  const { chats, searchQuery, deleteChat, setCurrentChat } = useChatStore();
  const { openChatSettings } = useUIStore();

  const filteredChats = chats.filter((chat) => {
    if (!searchQuery) return true;
    const title = chat.title || "New Chat";
    return title.toLowerCase().includes(searchQuery.toLowerCase());
  });

  const handleChatClick = (id: string) => {
    setCurrentChat(id);
    navigate(`/chat/${id}`);
  };

  const handleDeleteChat = (e: React.MouseEvent, id: string) => {
    e.stopPropagation();
    deleteChat(id);
    if (chatId === id) {
      navigate("/chat");
    }
  };

  const handleOpenSettings = (e: React.MouseEvent, id: string) => {
    e.stopPropagation();
    setCurrentChat(id);
    openChatSettings();
  };

  if (filteredChats.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center py-8 text-center">
        <MessageSquare className="h-12 w-12 text-muted-foreground/50 mb-2" />
        <p className="text-sm text-muted-foreground">
          {searchQuery ? "No chats found" : "No chats yet"}
        </p>
        <p className="text-xs text-muted-foreground mt-1">
          {searchQuery ? "Try a different search" : "Start a new conversation"}
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-1 py-2">
      {filteredChats.map((chat) => {
        const isActive = chatId === chat.id;
        const title = chat.title || "New Chat";

        return (
          <div
            key={chat.id}
            className={cn(
              "group flex items-center gap-2 rounded-lg px-3 py-2 cursor-pointer transition-colors",
              isActive
                ? "bg-accent text-accent-foreground"
                : "hover:bg-accent/50"
            )}
            onClick={() => handleChatClick(chat.id)}
          >
            <MessageSquare className="h-4 w-4 shrink-0 text-muted-foreground" />
            <div className="flex-1 min-w-0">
              <p className="text-sm font-medium truncate">{truncate(title, 30)}</p>
              <p className="text-xs text-muted-foreground">
                {formatDate(chat.updatedAt)}
              </p>
            </div>
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  className={cn(
                    "h-8 w-8 opacity-0 group-hover:opacity-100 transition-opacity",
                    isActive && "opacity-100"
                  )}
                  onClick={(e) => e.stopPropagation()}
                >
                  <MoreVertical className="h-4 w-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem onClick={(e) => handleOpenSettings(e as unknown as React.MouseEvent, chat.id)}>
                  <Settings className="h-4 w-4 mr-2" />
                  Settings
                </DropdownMenuItem>
                <DropdownMenuItem
                  className="text-destructive focus:text-destructive"
                  onClick={(e) => handleDeleteChat(e as unknown as React.MouseEvent, chat.id)}
                >
                  <Trash2 className="h-4 w-4 mr-2" />
                  Delete
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          </div>
        );
      })}
    </div>
  );
}
