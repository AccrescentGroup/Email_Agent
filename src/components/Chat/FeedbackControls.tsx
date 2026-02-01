import { useState } from "react";
import {
  ThumbsUp,
  ThumbsDown,
  ChevronDown,
  Zap,
  FileText,
  MessageSquare,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
  DropdownMenuSeparator,
  DropdownMenuLabel,
} from "@/components/ui/dropdown-menu";
import { useToast } from "@/components/ui/use-toast";
import { cn } from "@/lib/utils";

interface FeedbackControlsProps {
  messageId: string;
  onFeedback: (messageId: string, feedback: string) => void;
}

const STYLE_OPTIONS = [
  { id: "more_direct", label: "More direct", icon: Zap },
  { id: "shorter", label: "Shorter", icon: FileText },
  { id: "more_formal", label: "More formal", icon: MessageSquare },
  { id: "more_casual", label: "More casual", icon: MessageSquare },
  { id: "more_detailed", label: "More detailed", icon: FileText },
  { id: "simpler", label: "Simpler language", icon: MessageSquare },
];

export function FeedbackControls({ messageId, onFeedback }: FeedbackControlsProps) {
  const [liked, setLiked] = useState<boolean | null>(null);
  const { toast } = useToast();

  const handleThumbsUp = () => {
    setLiked(true);
    onFeedback(messageId, "positive");
    toast({
      title: "Thanks for the feedback!",
      description: "We'll remember your preference.",
    });
  };

  const handleThumbsDown = () => {
    setLiked(false);
    onFeedback(messageId, "negative");
    toast({
      title: "Thanks for the feedback",
      description: "We'll try to improve.",
    });
  };

  const handleStyleFeedback = (styleId: string) => {
    onFeedback(messageId, styleId);
    toast({
      title: "Style preference saved",
      description: "Future responses will reflect this preference.",
    });
  };

  return (
    <div className="flex items-center gap-1">
      <Button
        variant="ghost"
        size="icon"
        className={cn(
          "h-7 w-7",
          liked === true && "text-green-500 bg-green-500/10"
        )}
        onClick={handleThumbsUp}
      >
        <ThumbsUp className="h-3.5 w-3.5" />
      </Button>
      
      <Button
        variant="ghost"
        size="icon"
        className={cn(
          "h-7 w-7",
          liked === false && "text-red-500 bg-red-500/10"
        )}
        onClick={handleThumbsDown}
      >
        <ThumbsDown className="h-3.5 w-3.5" />
      </Button>

      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button variant="ghost" size="sm" className="h-7 px-2">
            <span className="text-xs">Style</span>
            <ChevronDown className="h-3 w-3 ml-1" />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="start" className="w-48">
          <DropdownMenuLabel className="text-xs text-muted-foreground">
            Adjust response style
          </DropdownMenuLabel>
          <DropdownMenuSeparator />
          {STYLE_OPTIONS.map((option) => (
            <DropdownMenuItem
              key={option.id}
              onClick={() => handleStyleFeedback(option.id)}
              className="flex items-center gap-2"
            >
              <option.icon className="h-4 w-4" />
              {option.label}
            </DropdownMenuItem>
          ))}
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
