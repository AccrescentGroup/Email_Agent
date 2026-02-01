import { useState } from "react";
import {
  Zap,
  Plus,
  Play,
  Pause,
  Settings,
  Trash2,
  Clock,
  TestTube,
  FileText,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { Separator } from "@/components/ui/separator";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { cn } from "@/lib/utils";

interface Automation {
  id: string;
  name: string;
  enabled: boolean;
  schedule: string;
  prompt: string;
  lastRun: number | null;
  status: "idle" | "running" | "error";
}

// Mock data
const MOCK_AUTOMATIONS: Automation[] = [
  {
    id: "1",
    name: "Auto-reply to inquiries",
    enabled: true,
    schedule: "Every 30 minutes",
    prompt: "Reply to customer inquiries with helpful information",
    lastRun: Date.now() / 1000 - 1800,
    status: "idle",
  },
  {
    id: "2",
    name: "Weekly digest",
    enabled: false,
    schedule: "Every Monday 9 AM",
    prompt: "Send a summary of important emails from the week",
    lastRun: Date.now() / 1000 - 604800,
    status: "idle",
  },
];

export function AutomationsPage() {
  const [automations, setAutomations] = useState<Automation[]>(MOCK_AUTOMATIONS);
  const [isCreateOpen, setIsCreateOpen] = useState(false);
  const [editingAutomation, setEditingAutomation] = useState<Automation | null>(null);

  const toggleAutomation = (id: string) => {
    setAutomations((prev) =>
      prev.map((a) => (a.id === id ? { ...a, enabled: !a.enabled } : a))
    );
  };

  const deleteAutomation = (id: string) => {
    setAutomations((prev) => prev.filter((a) => a.id !== id));
  };

  const formatLastRun = (timestamp: number | null) => {
    if (!timestamp) return "Never";
    const diff = Math.floor(Date.now() / 1000 - timestamp);
    if (diff < 60) return "Just now";
    if (diff < 3600) return `${Math.floor(diff / 60)} minutes ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)} hours ago`;
    return `${Math.floor(diff / 86400)} days ago`;
  };

  return (
    <div className="flex-1 flex flex-col h-full overflow-hidden">
      {/* Header */}
      <header className="flex items-center justify-between px-6 py-4 border-b bg-background/95 backdrop-blur">
        <div>
          <h1 className="text-2xl font-bold flex items-center gap-2">
            <Zap className="h-6 w-6 text-primary" />
            Automations
          </h1>
          <p className="text-sm text-muted-foreground mt-1">
            Create automated email workflows and responses
          </p>
        </div>
        <Button onClick={() => setIsCreateOpen(true)}>
          <Plus className="h-4 w-4 mr-2" />
          New Automation
        </Button>
      </header>

      {/* Content */}
      <div className="flex-1 overflow-auto p-6">
        {automations.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-center">
            <div className="h-16 w-16 rounded-full bg-primary/10 flex items-center justify-center mb-4">
              <Zap className="h-8 w-8 text-primary" />
            </div>
            <h2 className="text-xl font-semibold mb-2">No automations yet</h2>
            <p className="text-muted-foreground mb-4 max-w-md">
              Create automations to automatically respond to emails, send
              digests, and more.
            </p>
            <Button onClick={() => setIsCreateOpen(true)}>
              <Plus className="h-4 w-4 mr-2" />
              Create your first automation
            </Button>
          </div>
        ) : (
          <div className="max-w-4xl mx-auto space-y-4">
            {automations.map((automation) => (
              <div
                key={automation.id}
                className={cn(
                  "border rounded-lg p-4 transition-colors",
                  automation.enabled ? "bg-card" : "bg-muted/50"
                )}
              >
                <div className="flex items-start justify-between gap-4">
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      <h3 className="font-semibold truncate">{automation.name}</h3>
                      {automation.status === "running" && (
                        <span className="px-2 py-0.5 rounded-full bg-primary/10 text-primary text-xs font-medium">
                          Running
                        </span>
                      )}
                      {automation.status === "error" && (
                        <span className="px-2 py-0.5 rounded-full bg-destructive/10 text-destructive text-xs font-medium">
                          Error
                        </span>
                      )}
                    </div>
                    <p className="text-sm text-muted-foreground mt-1 line-clamp-2">
                      {automation.prompt}
                    </p>
                    <div className="flex items-center gap-4 mt-2 text-xs text-muted-foreground">
                      <span className="flex items-center gap-1">
                        <Clock className="h-3 w-3" />
                        {automation.schedule}
                      </span>
                      <span>Last run: {formatLastRun(automation.lastRun)}</span>
                    </div>
                  </div>

                  <div className="flex items-center gap-2">
                    <Switch
                      checked={automation.enabled}
                      onCheckedChange={() => toggleAutomation(automation.id)}
                    />
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => setEditingAutomation(automation)}
                    >
                      <Settings className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      title="Test automation"
                    >
                      <TestTube className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      title="View logs"
                    >
                      <FileText className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="text-destructive hover:text-destructive"
                      onClick={() => deleteAutomation(automation.id)}
                    >
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* Create/Edit Dialog */}
      <AutomationDialog
        open={isCreateOpen || !!editingAutomation}
        onOpenChange={(open) => {
          if (!open) {
            setIsCreateOpen(false);
            setEditingAutomation(null);
          }
        }}
        automation={editingAutomation}
        onSave={(automation) => {
          if (editingAutomation) {
            setAutomations((prev) =>
              prev.map((a) => (a.id === editingAutomation.id ? automation : a))
            );
          } else {
            setAutomations((prev) => [automation, ...prev]);
          }
          setIsCreateOpen(false);
          setEditingAutomation(null);
        }}
      />
    </div>
  );
}

interface AutomationDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  automation: Automation | null;
  onSave: (automation: Automation) => void;
}

function AutomationDialog({
  open,
  onOpenChange,
  automation,
  onSave,
}: AutomationDialogProps) {
  const [name, setName] = useState(automation?.name || "");
  const [schedule, setSchedule] = useState(automation?.schedule || "Every hour");
  const [prompt, setPrompt] = useState(automation?.prompt || "");

  const handleSave = () => {
    const newAutomation: Automation = {
      id: automation?.id || Math.random().toString(36).substring(2),
      name,
      enabled: automation?.enabled ?? true,
      schedule,
      prompt,
      lastRun: automation?.lastRun || null,
      status: "idle",
    };
    onSave(newAutomation);
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[600px]">
        <DialogHeader>
          <DialogTitle>
            {automation ? "Edit Automation" : "Create Automation"}
          </DialogTitle>
          <DialogDescription>
            Configure your automation settings and prompt.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="name">Name</Label>
            <Input
              id="name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g., Auto-reply to inquiries"
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="schedule">Schedule</Label>
            <Select value={schedule} onValueChange={setSchedule}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="Every 15 minutes">Every 15 minutes</SelectItem>
                <SelectItem value="Every 30 minutes">Every 30 minutes</SelectItem>
                <SelectItem value="Every hour">Every hour</SelectItem>
                <SelectItem value="Every 6 hours">Every 6 hours</SelectItem>
                <SelectItem value="Every day">Every day</SelectItem>
                <SelectItem value="Manual only">Manual only</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="space-y-2">
            <Label htmlFor="prompt">Prompt</Label>
            <Textarea
              id="prompt"
              value={prompt}
              onChange={(e) => setPrompt(e.target.value)}
              placeholder="Describe what this automation should do..."
              rows={4}
            />
            <p className="text-xs text-muted-foreground">
              Describe the automation's behavior. Be specific about what emails
              to match and how to respond.
            </p>
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={handleSave} disabled={!name.trim() || !prompt.trim()}>
            {automation ? "Save Changes" : "Create Automation"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
