import { useState } from "react";
import { X, Send, Plus, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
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
import { Separator } from "@/components/ui/separator";
import { EmailDraft } from "@/stores/uiStore";

interface DraftEditorProps {
  draft: Partial<EmailDraft>;
  onChange: (draft: Partial<EmailDraft>) => void;
  accounts: { id: number; email: string }[];
  signatures: { id: number; name: string; content: string }[];
  onSend: () => void;
  onCancel: () => void;
  isSending?: boolean;
}

export function DraftEditor({
  draft,
  onChange,
  accounts,
  signatures,
  onSend,
  onCancel,
  isSending = false,
}: DraftEditorProps) {
  const [showCc, setShowCc] = useState((draft.cc?.length ?? 0) > 0);
  const [showBcc, setShowBcc] = useState((draft.bcc?.length ?? 0) > 0);

  const updateField = <K extends keyof EmailDraft>(
    field: K,
    value: EmailDraft[K]
  ) => {
    onChange({ ...draft, [field]: value });
  };

  const selectedSignature = signatures.find(
    (s) => s.content === draft.signature
  );

  return (
    <div className="flex flex-col h-full border rounded-lg bg-card">
      {/* Header */}
      <div className="flex items-center justify-between px-4 py-3 border-b">
        <h3 className="font-semibold">New Email</h3>
        <div className="flex items-center gap-2">
          <Button variant="ghost" size="icon" onClick={onCancel}>
            <X className="h-4 w-4" />
          </Button>
        </div>
      </div>

      {/* Form */}
      <div className="flex-1 overflow-auto p-4 space-y-4">
        {/* From */}
        <div className="flex items-center gap-3">
          <Label className="w-16 text-right text-sm text-muted-foreground">
            From
          </Label>
          <Select
            value={draft.fromAccountId?.toString()}
            onValueChange={(v) => updateField("fromAccountId", parseInt(v))}
          >
            <SelectTrigger className="flex-1">
              <SelectValue placeholder="Select account" />
            </SelectTrigger>
            <SelectContent>
              {accounts.map((account) => (
                <SelectItem key={account.id} value={account.id.toString()}>
                  {account.email}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        {/* To */}
        <div className="flex items-center gap-3">
          <Label className="w-16 text-right text-sm text-muted-foreground">
            To
          </Label>
          <Input
            value={draft.to?.join(", ") ?? ""}
            onChange={(e) =>
              updateField(
                "to",
                e.target.value.split(",").map((s) => s.trim())
              )
            }
            placeholder="recipient@email.com"
            className="flex-1"
          />
          <div className="flex items-center gap-1">
            {!showCc && (
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setShowCc(true)}
              >
                Cc
              </Button>
            )}
            {!showBcc && (
              <Button
                variant="ghost"
                size="sm"
                onClick={() => setShowBcc(true)}
              >
                Bcc
              </Button>
            )}
          </div>
        </div>

        {/* CC */}
        {showCc && (
          <div className="flex items-center gap-3">
            <Label className="w-16 text-right text-sm text-muted-foreground">
              Cc
            </Label>
            <Input
              value={draft.cc?.join(", ") ?? ""}
              onChange={(e) =>
                updateField(
                  "cc",
                  e.target.value.split(",").map((s) => s.trim()).filter(Boolean)
                )
              }
              placeholder="cc@email.com"
              className="flex-1"
            />
            <Button
              variant="ghost"
              size="icon"
              onClick={() => {
                updateField("cc", []);
                setShowCc(false);
              }}
            >
              <Trash2 className="h-4 w-4" />
            </Button>
          </div>
        )}

        {/* BCC */}
        {showBcc && (
          <div className="flex items-center gap-3">
            <Label className="w-16 text-right text-sm text-muted-foreground">
              Bcc
            </Label>
            <Input
              value={draft.bcc?.join(", ") ?? ""}
              onChange={(e) =>
                updateField(
                  "bcc",
                  e.target.value.split(",").map((s) => s.trim()).filter(Boolean)
                )
              }
              placeholder="bcc@email.com"
              className="flex-1"
            />
            <Button
              variant="ghost"
              size="icon"
              onClick={() => {
                updateField("bcc", []);
                setShowBcc(false);
              }}
            >
              <Trash2 className="h-4 w-4" />
            </Button>
          </div>
        )}

        <Separator />

        {/* Subject */}
        <div className="flex items-center gap-3">
          <Label className="w-16 text-right text-sm text-muted-foreground">
            Subject
          </Label>
          <Input
            value={draft.subject ?? ""}
            onChange={(e) => updateField("subject", e.target.value)}
            placeholder="Email subject"
            className="flex-1"
          />
        </div>

        <Separator />

        {/* Body */}
        <Textarea
          value={draft.body ?? ""}
          onChange={(e) => updateField("body", e.target.value)}
          placeholder="Compose your message..."
          className="min-h-[200px] resize-none"
          rows={10}
        />

        {/* Signature */}
        <div className="flex items-center gap-3">
          <Label className="text-sm text-muted-foreground">Signature</Label>
          <Select
            value={selectedSignature?.id.toString() ?? ""}
            onValueChange={(v) => {
              const sig = signatures.find((s) => s.id.toString() === v);
              updateField("signature", sig?.content);
            }}
          >
            <SelectTrigger className="w-48">
              <SelectValue placeholder="No signature" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="">No signature</SelectItem>
              {signatures.map((sig) => (
                <SelectItem key={sig.id} value={sig.id.toString()}>
                  {sig.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        {draft.signature && (
          <div className="text-sm text-muted-foreground whitespace-pre-wrap p-3 bg-muted rounded-md">
            {draft.signature}
          </div>
        )}
      </div>

      {/* Footer */}
      <div className="flex items-center justify-between px-4 py-3 border-t">
        <Button variant="outline" onClick={onCancel}>
          Cancel
        </Button>
        <Button onClick={onSend} disabled={isSending}>
          <Send className="h-4 w-4 mr-2" />
          {isSending ? "Sending..." : "Send"}
        </Button>
      </div>
    </div>
  );
}
