import { useState } from "react";
import {
  Settings,
  Moon,
  Sun,
  FolderOpen,
  Key,
  Trash2,
  Download,
  Sparkles,
  FileSignature,
  Plus,
  Edit,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { Separator } from "@/components/ui/separator";
import { Textarea } from "@/components/ui/textarea";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useThemeStore } from "@/stores/themeStore";
import { cn } from "@/lib/utils";

interface Signature {
  id: number;
  name: string;
  content: string;
  isDefault: boolean;
}

const MOCK_SIGNATURES: Signature[] = [
  { id: 1, name: "Personal", content: "Best regards,\nJohn", isDefault: true },
  { id: 2, name: "Work", content: "Best,\nJohn Doe\nSoftware Engineer", isDefault: false },
];

const AVAILABLE_MODELS = [
  { id: "llama3.2:3b", name: "Llama 3.2 3B", size: "2.0 GB", downloaded: true },
  { id: "llama3.2:1b", name: "Llama 3.2 1B", size: "1.3 GB", downloaded: false },
  { id: "mistral:7b", name: "Mistral 7B", size: "4.1 GB", downloaded: false },
  { id: "phi3:mini", name: "Phi-3 Mini", size: "2.3 GB", downloaded: false },
];

export function SettingsPage() {
  const { theme, toggleTheme } = useThemeStore();
  const [signatures, setSignatures] = useState<Signature[]>(MOCK_SIGNATURES);
  const [editingSignature, setEditingSignature] = useState<Signature | null>(null);
  const [isSignatureDialogOpen, setIsSignatureDialogOpen] = useState(false);
  const [storagePath, setStoragePath] = useState("~/Library/Application Support/MailAgent");
  const [defaultModel, setDefaultModel] = useState("llama3.2:3b");

  const handleSaveSignature = (signature: Signature) => {
    if (editingSignature) {
      setSignatures((prev) =>
        prev.map((s) => (s.id === signature.id ? signature : s))
      );
    } else {
      setSignatures((prev) => [...prev, { ...signature, id: Date.now() }]);
    }
    setIsSignatureDialogOpen(false);
    setEditingSignature(null);
  };

  const handleDeleteSignature = (id: number) => {
    setSignatures((prev) => prev.filter((s) => s.id !== id));
  };

  const handleSetDefaultSignature = (id: number) => {
    setSignatures((prev) =>
      prev.map((s) => ({ ...s, isDefault: s.id === id }))
    );
  };

  return (
    <div className="flex-1 flex flex-col h-full overflow-hidden">
      {/* Header */}
      <header className="flex items-center justify-between px-6 py-4 border-b bg-background/95 backdrop-blur">
        <div>
          <h1 className="text-2xl font-bold flex items-center gap-2">
            <Settings className="h-6 w-6 text-primary" />
            Settings
          </h1>
          <p className="text-sm text-muted-foreground mt-1">
            Manage your preferences and configuration
          </p>
        </div>
      </header>

      {/* Content */}
      <div className="flex-1 overflow-auto p-6">
        <div className="max-w-2xl mx-auto space-y-8">
          {/* Appearance */}
          <section className="space-y-4">
            <h2 className="text-lg font-semibold flex items-center gap-2">
              {theme === "dark" ? (
                <Moon className="h-5 w-5" />
              ) : (
                <Sun className="h-5 w-5" />
              )}
              Appearance
            </h2>
            <div className="flex items-center justify-between p-4 border rounded-lg">
              <div>
                <Label>Dark Mode</Label>
                <p className="text-sm text-muted-foreground">
                  Toggle between light and dark theme
                </p>
              </div>
              <Switch checked={theme === "dark"} onCheckedChange={toggleTheme} />
            </div>
          </section>

          <Separator />

          {/* Models */}
          <section className="space-y-4">
            <h2 className="text-lg font-semibold flex items-center gap-2">
              <Sparkles className="h-5 w-5" />
              AI Models
            </h2>
            <div className="space-y-3">
              <div className="flex items-center justify-between">
                <Label>Default Model</Label>
                <Select value={defaultModel} onValueChange={setDefaultModel}>
                  <SelectTrigger className="w-48">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {AVAILABLE_MODELS.filter((m) => m.downloaded).map((model) => (
                      <SelectItem key={model.id} value={model.id}>
                        {model.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                {AVAILABLE_MODELS.map((model) => (
                  <div
                    key={model.id}
                    className="flex items-center justify-between p-3 border rounded-lg"
                  >
                    <div>
                      <p className="font-medium">{model.name}</p>
                      <p className="text-sm text-muted-foreground">
                        Size: {model.size}
                      </p>
                    </div>
                    {model.downloaded ? (
                      <span className="text-sm text-green-500 flex items-center gap-1">
                        Downloaded
                      </span>
                    ) : (
                      <Button size="sm" variant="outline">
                        <Download className="h-4 w-4 mr-2" />
                        Download
                      </Button>
                    )}
                  </div>
                ))}
              </div>
            </div>
          </section>

          <Separator />

          {/* Signatures */}
          <section className="space-y-4">
            <div className="flex items-center justify-between">
              <h2 className="text-lg font-semibold flex items-center gap-2">
                <FileSignature className="h-5 w-5" />
                Email Signatures
              </h2>
              <Button
                size="sm"
                variant="outline"
                onClick={() => {
                  setEditingSignature(null);
                  setIsSignatureDialogOpen(true);
                }}
              >
                <Plus className="h-4 w-4 mr-2" />
                Add Signature
              </Button>
            </div>
            <div className="space-y-2">
              {signatures.map((sig) => (
                <div
                  key={sig.id}
                  className={cn(
                    "p-4 border rounded-lg",
                    sig.isDefault && "border-primary"
                  )}
                >
                  <div className="flex items-start justify-between">
                    <div>
                      <div className="flex items-center gap-2">
                        <p className="font-medium">{sig.name}</p>
                        {sig.isDefault && (
                          <span className="text-xs px-2 py-0.5 bg-primary/10 text-primary rounded-full">
                            Default
                          </span>
                        )}
                      </div>
                      <pre className="text-sm text-muted-foreground mt-2 font-sans whitespace-pre-wrap">
                        {sig.content}
                      </pre>
                    </div>
                    <div className="flex items-center gap-2">
                      {!sig.isDefault && (
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() => handleSetDefaultSignature(sig.id)}
                        >
                          Set Default
                        </Button>
                      )}
                      <Button
                        size="icon"
                        variant="ghost"
                        onClick={() => {
                          setEditingSignature(sig);
                          setIsSignatureDialogOpen(true);
                        }}
                      >
                        <Edit className="h-4 w-4" />
                      </Button>
                      <Button
                        size="icon"
                        variant="ghost"
                        className="text-destructive hover:text-destructive"
                        onClick={() => handleDeleteSignature(sig.id)}
                      >
                        <Trash2 className="h-4 w-4" />
                      </Button>
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </section>

          <Separator />

          {/* Storage */}
          <section className="space-y-4">
            <h2 className="text-lg font-semibold flex items-center gap-2">
              <FolderOpen className="h-5 w-5" />
              Storage
            </h2>
            <div className="space-y-4">
              <div className="space-y-2">
                <Label>Data Storage Location</Label>
                <div className="flex gap-2">
                  <Input
                    value={storagePath}
                    onChange={(e) => setStoragePath(e.target.value)}
                    className="flex-1"
                  />
                  <Button variant="outline">Browse</Button>
                </div>
                <p className="text-xs text-muted-foreground">
                  Location where emails, attachments, and vector data are stored
                </p>
              </div>
            </div>
          </section>

          <Separator />

          {/* Danger Zone */}
          <section className="space-y-4">
            <h2 className="text-lg font-semibold text-destructive flex items-center gap-2">
              <Trash2 className="h-5 w-5" />
              Danger Zone
            </h2>
            <div className="border border-destructive/50 rounded-lg p-4 space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Delete All Data</p>
                  <p className="text-sm text-muted-foreground">
                    Permanently delete all emails, chats, and settings
                  </p>
                </div>
                <Button variant="destructive">Delete All</Button>
              </div>
            </div>
          </section>
        </div>
      </div>

      {/* Signature Dialog */}
      <SignatureDialog
        open={isSignatureDialogOpen}
        onOpenChange={(open) => {
          setIsSignatureDialogOpen(open);
          if (!open) setEditingSignature(null);
        }}
        signature={editingSignature}
        onSave={handleSaveSignature}
      />
    </div>
  );
}

interface SignatureDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  signature: Signature | null;
  onSave: (signature: Signature) => void;
}

function SignatureDialog({
  open,
  onOpenChange,
  signature,
  onSave,
}: SignatureDialogProps) {
  const [name, setName] = useState(signature?.name || "");
  const [content, setContent] = useState(signature?.content || "");

  const handleSave = () => {
    onSave({
      id: signature?.id || 0,
      name,
      content,
      isDefault: signature?.isDefault || false,
    });
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {signature ? "Edit Signature" : "Add Signature"}
          </DialogTitle>
          <DialogDescription>
            Create an email signature to use in your messages.
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 py-4">
          <div className="space-y-2">
            <Label htmlFor="sig-name">Name</Label>
            <Input
              id="sig-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g., Personal, Work"
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="sig-content">Signature Content</Label>
            <Textarea
              id="sig-content"
              value={content}
              onChange={(e) => setContent(e.target.value)}
              placeholder="Best regards,\nYour Name"
              rows={4}
            />
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button onClick={handleSave} disabled={!name.trim() || !content.trim()}>
            {signature ? "Save Changes" : "Add Signature"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
