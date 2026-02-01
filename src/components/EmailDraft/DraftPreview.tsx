import { useState } from "react";
import { Send, Edit, X, Mail, User, Users } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Separator } from "@/components/ui/separator";
import { useUIStore, EmailDraft } from "@/stores/uiStore";
import { useToast } from "@/components/ui/use-toast";

interface DraftPreviewProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  draft: EmailDraft | null;
  onSend: (draft: EmailDraft) => Promise<void>;
  onEdit: (draft: EmailDraft) => void;
}

export function DraftPreview({
  open,
  onOpenChange,
  draft,
  onSend,
  onEdit,
}: DraftPreviewProps) {
  const [isSending, setIsSending] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const [editedDraft, setEditedDraft] = useState<EmailDraft | null>(null);
  const { toast } = useToast();

  const handleEdit = () => {
    if (draft) {
      setEditedDraft({ ...draft });
      setIsEditing(true);
    }
  };

  const handleSaveEdit = () => {
    if (editedDraft) {
      onEdit(editedDraft);
      setIsEditing(false);
    }
  };

  const handleSend = async () => {
    if (!draft) return;

    setIsSending(true);
    try {
      await onSend(draft);
      toast({
        title: "Email sent",
        description: "Your email has been sent successfully.",
      });
      onOpenChange(false);
    } catch (error) {
      toast({
        title: "Failed to send",
        description: error instanceof Error ? error.message : "An error occurred",
        variant: "destructive",
      });
    } finally {
      setIsSending(false);
    }
  };

  if (!draft) return null;

  const displayDraft = isEditing ? editedDraft : draft;
  if (!displayDraft) return null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[600px] max-h-[80vh] overflow-hidden flex flex-col">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Mail className="h-5 w-5" />
            {isEditing ? "Edit Email" : "Review Email"}
          </DialogTitle>
          <DialogDescription>
            {isEditing
              ? "Make changes to your email before sending."
              : "Review your email before sending. You can edit or cancel."}
          </DialogDescription>
        </DialogHeader>

        <div className="flex-1 overflow-auto space-y-4 py-4">
          {/* To */}
          <div className="space-y-2">
            <Label className="flex items-center gap-2 text-sm font-medium">
              <User className="h-4 w-4" />
              To
            </Label>
            {isEditing ? (
              <Input
                value={displayDraft.to.join(", ")}
                onChange={(e) =>
                  setEditedDraft({
                    ...displayDraft,
                    to: e.target.value.split(",").map((s) => s.trim()),
                  })
                }
                placeholder="recipient@email.com"
              />
            ) : (
              <p className="text-sm px-3 py-2 bg-muted rounded-md">
                {displayDraft.to.join(", ")}
              </p>
            )}
          </div>

          {/* CC */}
          {(displayDraft.cc.length > 0 || isEditing) && (
            <div className="space-y-2">
              <Label className="flex items-center gap-2 text-sm font-medium">
                <Users className="h-4 w-4" />
                CC
              </Label>
              {isEditing ? (
                <Input
                  value={displayDraft.cc.join(", ")}
                  onChange={(e) =>
                    setEditedDraft({
                      ...displayDraft,
                      cc: e.target.value.split(",").map((s) => s.trim()).filter(Boolean),
                    })
                  }
                  placeholder="cc@email.com"
                />
              ) : (
                <p className="text-sm px-3 py-2 bg-muted rounded-md">
                  {displayDraft.cc.join(", ")}
                </p>
              )}
            </div>
          )}

          {/* BCC */}
          {(displayDraft.bcc.length > 0 || isEditing) && (
            <div className="space-y-2">
              <Label className="text-sm font-medium">BCC</Label>
              {isEditing ? (
                <Input
                  value={displayDraft.bcc.join(", ")}
                  onChange={(e) =>
                    setEditedDraft({
                      ...displayDraft,
                      bcc: e.target.value.split(",").map((s) => s.trim()).filter(Boolean),
                    })
                  }
                  placeholder="bcc@email.com"
                />
              ) : (
                <p className="text-sm px-3 py-2 bg-muted rounded-md">
                  {displayDraft.bcc.join(", ")}
                </p>
              )}
            </div>
          )}

          <Separator />

          {/* Subject */}
          <div className="space-y-2">
            <Label className="text-sm font-medium">Subject</Label>
            {isEditing ? (
              <Input
                value={displayDraft.subject}
                onChange={(e) =>
                  setEditedDraft({ ...displayDraft, subject: e.target.value })
                }
                placeholder="Email subject"
              />
            ) : (
              <p className="text-sm font-medium px-3 py-2 bg-muted rounded-md">
                {displayDraft.subject}
              </p>
            )}
          </div>

          <Separator />

          {/* Body */}
          <div className="space-y-2">
            <Label className="text-sm font-medium">Message</Label>
            {isEditing ? (
              <Textarea
                value={displayDraft.body}
                onChange={(e) =>
                  setEditedDraft({ ...displayDraft, body: e.target.value })
                }
                rows={8}
                placeholder="Email body"
              />
            ) : (
              <div className="text-sm px-3 py-2 bg-muted rounded-md whitespace-pre-wrap min-h-[150px]">
                {displayDraft.body}
              </div>
            )}
          </div>

          {/* Signature */}
          {displayDraft.signature && (
            <>
              <Separator />
              <div className="space-y-2">
                <Label className="text-sm font-medium text-muted-foreground">
                  Signature
                </Label>
                <div className="text-sm px-3 py-2 bg-muted/50 rounded-md whitespace-pre-wrap text-muted-foreground">
                  {displayDraft.signature}
                </div>
              </div>
            </>
          )}
        </div>

        <DialogFooter className="gap-2">
          {isEditing ? (
            <>
              <Button variant="outline" onClick={() => setIsEditing(false)}>
                Cancel
              </Button>
              <Button onClick={handleSaveEdit}>Save Changes</Button>
            </>
          ) : (
            <>
              <Button variant="outline" onClick={() => onOpenChange(false)}>
                <X className="h-4 w-4 mr-2" />
                Cancel
              </Button>
              <Button variant="outline" onClick={handleEdit}>
                <Edit className="h-4 w-4 mr-2" />
                Edit
              </Button>
              <Button onClick={handleSend} disabled={isSending}>
                <Send className="h-4 w-4 mr-2" />
                {isSending ? "Sending..." : "Send Email"}
              </Button>
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
