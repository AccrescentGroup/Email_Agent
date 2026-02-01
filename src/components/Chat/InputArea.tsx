import { useState, useRef, useEffect, KeyboardEvent } from "react";
import { Send, Paperclip, ChevronDown, Sparkles } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { useChatStore } from "@/stores/chatStore";
import { cn } from "@/lib/utils";

const AVAILABLE_MODELS = [
  { id: "llama3.2:3b", name: "Llama 3.2 3B", size: "2.0 GB" },
  { id: "llama3.2:1b", name: "Llama 3.2 1B", size: "1.3 GB" },
  { id: "mistral:7b", name: "Mistral 7B", size: "4.1 GB" },
  { id: "phi3:mini", name: "Phi-3 Mini", size: "2.3 GB" },
];

export function InputArea() {
  const [input, setInput] = useState("");
  const [selectedModel, setSelectedModel] = useState(AVAILABLE_MODELS[0]);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const { sendMessage, isSending, currentChatId, updateChat, chats } = useChatStore();

  const currentChat = chats.find((c) => c.id === currentChatId);

  // Auto-resize textarea
  useEffect(() => {
    if (textareaRef.current) {
      textareaRef.current.style.height = "auto";
      textareaRef.current.style.height = `${Math.min(textareaRef.current.scrollHeight, 200)}px`;
    }
  }, [input]);

  const handleSubmit = async () => {
    if (!input.trim() || isSending || !currentChatId) return;

    const message = input.trim();
    setInput("");

    // Reset textarea height
    if (textareaRef.current) {
      textareaRef.current.style.height = "auto";
    }

    await sendMessage(message);
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSubmit();
    }
  };

  const handleModelChange = (model: typeof AVAILABLE_MODELS[0]) => {
    setSelectedModel(model);
    if (currentChatId) {
      updateChat(currentChatId, { defaultModel: model.id });
    }
  };

  return (
    <div className="border-t bg-background p-4">
      <div className="max-w-3xl mx-auto">
        <div className="relative flex items-end gap-2">
          {/* Model selector */}
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                variant="outline"
                size="sm"
                className="gap-1 shrink-0 h-10"
              >
                <Sparkles className="h-4 w-4" />
                <span className="hidden sm:inline">{selectedModel.name}</span>
                <ChevronDown className="h-3 w-3" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-56">
              {AVAILABLE_MODELS.map((model) => (
                <DropdownMenuItem
                  key={model.id}
                  onClick={() => handleModelChange(model)}
                  className={cn(
                    "flex items-center justify-between",
                    model.id === selectedModel.id && "bg-accent"
                  )}
                >
                  <span>{model.name}</span>
                  <span className="text-xs text-muted-foreground">{model.size}</span>
                </DropdownMenuItem>
              ))}
            </DropdownMenuContent>
          </DropdownMenu>

          {/* Input area */}
          <div className="flex-1 relative">
            <Textarea
              ref={textareaRef}
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder="Ask about your emails..."
              className="min-h-[44px] max-h-[200px] pr-12 resize-none"
              disabled={isSending || !currentChatId}
              rows={1}
            />
            <Button
              size="icon"
              className="absolute right-2 bottom-2 h-8 w-8"
              onClick={handleSubmit}
              disabled={!input.trim() || isSending || !currentChatId}
            >
              <Send className="h-4 w-4" />
            </Button>
          </div>
        </div>

        <div className="flex items-center justify-between mt-2 text-xs text-muted-foreground">
          <div className="flex items-center gap-4">
            <span>
              Press <kbd className="px-1 py-0.5 rounded bg-muted">Enter</kbd> to send,{" "}
              <kbd className="px-1 py-0.5 rounded bg-muted">Shift+Enter</kbd> for new line
            </span>
          </div>
          <span>
            {currentChat?.requireSendApproval
              ? "Send approval: ON"
              : "Send approval: OFF"}
          </span>
        </div>
      </div>
    </div>
  );
}
