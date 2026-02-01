import { useState, useEffect } from "react";
import { Settings, Mail, Sparkles, Shield, FileSignature } from "lucide-react";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Separator } from "@/components/ui/separator";
import { Chat, useChatStore } from "@/stores/chatStore";

interface ChatSettingsModalProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  chat: Chat | undefined;
}

// Mock data - will be replaced with actual data from backend
const MOCK_ACCOUNTS = [
  { id: 1, email: "john@gmail.com", provider: "gmail" },
  { id: 2, email: "john.work@gmail.com", provider: "gmail" },
];

const MOCK_SIGNATURES = [
  { id: 1, name: "Personal", content: "Best regards,\nJohn", isDefault: true },
  { id: 2, name: "Work", content: "Best,\nJohn Doe\nSoftware Engineer", isDefault: false },
];

const AVAILABLE_MODELS = [
  { id: "llama3.2:3b", name: "Llama 3.2 3B" },
  { id: "llama3.2:1b", name: "Llama 3.2 1B" },
  { id: "mistral:7b", name: "Mistral 7B" },
  { id: "phi3:mini", name: "Phi-3 Mini" },
];

export function ChatSettingsModal({ open, onOpenChange, chat }: ChatSettingsModalProps) {
  const { updateChat } = useChatStore();
  
  const [selectedAccounts, setSelectedAccounts] = useState<number[]>([]);
  const [selectedModel, setSelectedModel] = useState("");
  const [requireApproval, setRequireApproval] = useState(true);
  const [selectedSignature, setSelectedSignature] = useState<string>("");

  useEffect(() => {
    if (chat) {
      setSelectedAccounts(chat.accountIds);
      setSelectedModel(chat.defaultModel);
      setRequireApproval(chat.requireSendApproval);
      setSelectedSignature(chat.signatureId?.toString() || "");
    }
  }, [chat]);

  const handleSave = () => {
    if (chat) {
      updateChat(chat.id, {
        accountIds: selectedAccounts,
        defaultModel: selectedModel,
        requireSendApproval: requireApproval,
        signatureId: selectedSignature ? parseInt(selectedSignature) : null,
      });
    }
    onOpenChange(false);
  };

  const toggleAccount = (accountId: number) => {
    setSelectedAccounts((prev) =>
      prev.includes(accountId)
        ? prev.filter((id) => id !== accountId)
        : [...prev, accountId]
    );
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Settings className="h-5 w-5" />
            Chat Settings
          </DialogTitle>
          <DialogDescription>
            Configure settings for this chat session.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-6 py-4">
          {/* Email Accounts */}
          <div className="space-y-3">
            <div className="flex items-center gap-2">
              <Mail className="h-4 w-4 text-muted-foreground" />
              <Label className="text-sm font-medium">Email Accounts</Label>
            </div>
            <p className="text-xs text-muted-foreground">
              Select which email accounts to search and send from.
            </p>
            <div className="space-y-2">
              {MOCK_ACCOUNTS.length === 0 ? (
                <p className="text-sm text-muted-foreground italic">
                  No accounts connected. Add accounts in Settings.
                </p>
              ) : (
                MOCK_ACCOUNTS.map((account) => (
                  <div key={account.id} className="flex items-center space-x-2">
                    <Checkbox
                      id={`account-${account.id}`}
                      checked={selectedAccounts.includes(account.id)}
                      onCheckedChange={() => toggleAccount(account.id)}
                    />
                    <label
                      htmlFor={`account-${account.id}`}
                      className="text-sm font-medium leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-70 cursor-pointer"
                    >
                      {account.email}
                    </label>
                  </div>
                ))
              )}
            </div>
          </div>

          <Separator />

          {/* Model Selection */}
          <div className="space-y-3">
            <div className="flex items-center gap-2">
              <Sparkles className="h-4 w-4 text-muted-foreground" />
              <Label className="text-sm font-medium">Default Model</Label>
            </div>
            <Select value={selectedModel} onValueChange={setSelectedModel}>
              <SelectTrigger>
                <SelectValue placeholder="Select a model" />
              </SelectTrigger>
              <SelectContent>
                {AVAILABLE_MODELS.map((model) => (
                  <SelectItem key={model.id} value={model.id}>
                    {model.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <Separator />

          {/* Signature */}
          <div className="space-y-3">
            <div className="flex items-center gap-2">
              <FileSignature className="h-4 w-4 text-muted-foreground" />
              <Label className="text-sm font-medium">Email Signature</Label>
            </div>
            <Select value={selectedSignature} onValueChange={setSelectedSignature}>
              <SelectTrigger>
                <SelectValue placeholder="Select a signature" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="">No signature</SelectItem>
                {MOCK_SIGNATURES.map((sig) => (
                  <SelectItem key={sig.id} value={sig.id.toString()}>
                    {sig.name} {sig.isDefault && "(Default)"}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <Separator />

          {/* Safety Settings */}
          <div className="space-y-3">
            <div className="flex items-center gap-2">
              <Shield className="h-4 w-4 text-muted-foreground" />
              <Label className="text-sm font-medium">Safety</Label>
            </div>
            <div className="flex items-center justify-between">
              <div className="space-y-0.5">
                <Label htmlFor="approval-toggle" className="text-sm">
                  Require send approval
                </Label>
                <p className="text-xs text-muted-foreground">
                  Review and approve emails before they are sent
                </p>
              </div>
              <Switch
                id="approval-toggle"
                checked={requireApproval}
                onCheckedChange={setRequireApproval}
              />
            </div>
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={handleSave}>Save changes</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
