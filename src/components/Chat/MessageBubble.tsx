import { Bot, User, ExternalLink, ThumbsUp, ThumbsDown, MoreHorizontal } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { ChatMessage, Citation } from "@/stores/chatStore";
import { cn, formatDate } from "@/lib/utils";

interface MessageBubbleProps {
  message: ChatMessage;
}

export function MessageBubble({ message }: MessageBubbleProps) {
  const isUser = message.role === "user";
  const isAssistant = message.role === "assistant";

  return (
    <div
      className={cn(
        "flex gap-3 animate-message",
        isUser ? "justify-end" : "justify-start"
      )}
    >
      {!isUser && (
        <div className="h-8 w-8 rounded-full bg-primary/10 flex items-center justify-center shrink-0">
          <Bot className="h-4 w-4 text-primary" />
        </div>
      )}

      <div
        className={cn(
          "flex flex-col max-w-[80%]",
          isUser && "items-end"
        )}
      >
        <div
          className={cn(
            "px-4 py-3 rounded-2xl",
            isUser
              ? "bg-primary text-primary-foreground rounded-br-md"
              : "bg-muted rounded-bl-md"
          )}
        >
          <p className="text-sm whitespace-pre-wrap">{message.content}</p>
        </div>

        {/* Citations */}
        {message.citations && message.citations.length > 0 && (
          <div className="mt-2 space-y-1 w-full">
            <p className="text-xs text-muted-foreground mb-1">Sources:</p>
            {message.citations.map((citation, index) => (
              <CitationCard key={citation.id} citation={citation} index={index + 1} />
            ))}
          </div>
        )}

        {/* Message metadata and actions */}
        <div className={cn(
          "flex items-center gap-2 mt-1",
          isUser && "flex-row-reverse"
        )}>
          <span className="text-xs text-muted-foreground">
            {formatDate(message.createdAt)}
          </span>
          
          {message.modelUsed && (
            <span className="text-xs text-muted-foreground">
              · {message.modelUsed}
            </span>
          )}

          {isAssistant && (
            <div className="flex items-center gap-1 ml-2">
              <Button variant="ghost" size="icon" className="h-6 w-6">
                <ThumbsUp className="h-3 w-3" />
              </Button>
              <Button variant="ghost" size="icon" className="h-6 w-6">
                <ThumbsDown className="h-3 w-3" />
              </Button>
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button variant="ghost" size="icon" className="h-6 w-6">
                    <MoreHorizontal className="h-3 w-3" />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="start">
                  <DropdownMenuItem>More direct</DropdownMenuItem>
                  <DropdownMenuItem>Shorter</DropdownMenuItem>
                  <DropdownMenuItem>More formal</DropdownMenuItem>
                  <DropdownMenuItem>More casual</DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            </div>
          )}
        </div>
      </div>

      {isUser && (
        <div className="h-8 w-8 rounded-full bg-secondary flex items-center justify-center shrink-0">
          <User className="h-4 w-4" />
        </div>
      )}
    </div>
  );
}

interface CitationCardProps {
  citation: Citation;
  index: number;
}

function CitationCard({ citation, index }: CitationCardProps) {
  const handleOpen = () => {
    // TODO: Open email in Gmail or show in modal
    console.log("Opening email:", citation.messageId);
  };

  return (
    <button
      onClick={handleOpen}
      className="w-full flex items-start gap-2 p-2 rounded-lg bg-background border hover:bg-accent/50 transition-colors text-left"
    >
      <span className="h-5 w-5 rounded-full bg-primary/10 flex items-center justify-center text-xs font-medium text-primary shrink-0">
        {index}
      </span>
      <div className="flex-1 min-w-0">
        <p className="text-sm font-medium truncate">{citation.subject}</p>
        <p className="text-xs text-muted-foreground truncate">{citation.snippet}</p>
        <p className="text-xs text-muted-foreground mt-0.5">
          {formatDate(citation.date)}
        </p>
      </div>
      <ExternalLink className="h-4 w-4 text-muted-foreground shrink-0" />
    </button>
  );
}
