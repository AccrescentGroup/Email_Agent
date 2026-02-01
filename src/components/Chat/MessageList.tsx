import { useEffect, useRef } from "react";
import { Bot, User, Loader2 } from "lucide-react";
import { ScrollArea } from "@/components/ui/scroll-area";
import { MessageBubble } from "./MessageBubble";
import { useChatStore } from "@/stores/chatStore";
import { cn } from "@/lib/utils";

export function MessageList() {
  const { messages, isLoading, isSending } = useChatStore();
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // Scroll to bottom when new messages arrive
    if (scrollRef.current) {
      scrollRef.current.scrollTop = scrollRef.current.scrollHeight;
    }
  }, [messages, isSending]);

  if (messages.length === 0 && !isLoading) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-8 text-center">
        <div className="max-w-sm space-y-4">
          <div className="h-16 w-16 rounded-full bg-primary/10 flex items-center justify-center mx-auto">
            <Bot className="h-8 w-8 text-primary" />
          </div>
          <div className="space-y-2">
            <h3 className="text-xl font-semibold">How can I help you?</h3>
            <p className="text-muted-foreground">
              Ask me anything about your emails. I can search, summarize,
              draft responses, and more.
            </p>
          </div>
        </div>
      </div>
    );
  }

  return (
    <ScrollArea className="flex-1 h-full" ref={scrollRef}>
      <div className="max-w-3xl mx-auto px-4 py-6 space-y-6">
        {messages.map((message) => (
          <MessageBubble key={message.id} message={message} />
        ))}

        {/* Typing indicator */}
        {isSending && (
          <div
            className={cn(
              "flex gap-3 animate-fade-in",
              "justify-start"
            )}
          >
            <div className="h-8 w-8 rounded-full bg-primary/10 flex items-center justify-center shrink-0">
              <Bot className="h-4 w-4 text-primary" />
            </div>
            <div className="px-4 py-3 rounded-2xl bg-muted max-w-[80%]">
              <div className="flex items-center gap-1">
                <span className="h-2 w-2 rounded-full bg-muted-foreground/50 typing-dot" />
                <span className="h-2 w-2 rounded-full bg-muted-foreground/50 typing-dot" />
                <span className="h-2 w-2 rounded-full bg-muted-foreground/50 typing-dot" />
              </div>
            </div>
          </div>
        )}
      </div>
    </ScrollArea>
  );
}
