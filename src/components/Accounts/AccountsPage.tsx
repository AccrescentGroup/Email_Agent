import { useState } from "react";
import {
  Mail,
  Plus,
  Trash2,
  RefreshCw,
  CheckCircle2,
  AlertCircle,
  Loader2,
  RotateCcw,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { cn } from "@/lib/utils";
import { accountApi } from "@/services/tauriApi";
import { useToast } from "@/components/ui/use-toast";
import { open } from "@tauri-apps/api/shell";

interface Account {
  id: number;
  email: string;
  provider: "gmail";
  status: "connected" | "syncing" | "error";
  lastSync: number | null;
  emailCount: number;
}

// Mock data
const MOCK_ACCOUNTS: Account[] = [
  {
    id: 1,
    email: "john@gmail.com",
    provider: "gmail",
    status: "connected",
    lastSync: Date.now() / 1000 - 3600,
    emailCount: 1543,
  },
  {
    id: 2,
    email: "john.work@gmail.com",
    provider: "gmail",
    status: "syncing",
    lastSync: Date.now() / 1000 - 7200,
    emailCount: 892,
  },
];

export function AccountsPage() {
  const [accounts, setAccounts] = useState<Account[]>(MOCK_ACCOUNTS);
  const [isConnectOpen, setIsConnectOpen] = useState(false);
  const [deleteAccount, setDeleteAccount] = useState<Account | null>(null);
  const [resetAccount, setResetAccount] = useState<Account | null>(null);
  const [isConnecting, setIsConnecting] = useState(false);
  const { toast } = useToast();

  const formatLastSync = (timestamp: number | null) => {
    if (!timestamp) return "Never";
    const diff = Math.floor(Date.now() / 1000 - timestamp);
    if (diff < 60) return "Just now";
    if (diff < 3600) return `${Math.floor(diff / 60)} minutes ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)} hours ago`;
    return `${Math.floor(diff / 86400)} days ago`;
  };

  const handleSync = (accountId: number) => {
    setAccounts((prev) =>
      prev.map((a) =>
        a.id === accountId ? { ...a, status: "syncing" as const } : a
      )
    );
    // Simulate sync
    setTimeout(() => {
      setAccounts((prev) =>
        prev.map((a) =>
          a.id === accountId
            ? { ...a, status: "connected" as const, lastSync: Date.now() / 1000 }
            : a
        )
      );
    }, 3000);
  };

  const handleDelete = () => {
    if (deleteAccount) {
      setAccounts((prev) => prev.filter((a) => a.id !== deleteAccount.id));
      setDeleteAccount(null);
    }
  };

  const handleReset = () => {
    if (resetAccount) {
      // Reset account data (will re-sync from scratch)
      setAccounts((prev) =>
        prev.map((a) =>
          a.id === resetAccount.id
            ? { ...a, emailCount: 0, lastSync: null, status: "syncing" as const }
            : a
        )
      );
      setResetAccount(null);
    }
  };

  const getStatusIcon = (status: Account["status"]) => {
    switch (status) {
      case "connected":
        return <CheckCircle2 className="h-5 w-5 text-green-500" />;
      case "syncing":
        return <Loader2 className="h-5 w-5 text-primary animate-spin" />;
      case "error":
        return <AlertCircle className="h-5 w-5 text-destructive" />;
    }
  };

  return (
    <div className="flex-1 flex flex-col h-full overflow-hidden">
      {/* Header */}
      <header className="flex items-center justify-between px-6 py-4 border-b bg-background/95 backdrop-blur">
        <div>
          <h1 className="text-2xl font-bold flex items-center gap-2">
            <Mail className="h-6 w-6 text-primary" />
            Email Accounts
          </h1>
          <p className="text-sm text-muted-foreground mt-1">
            Connect and manage your email accounts
          </p>
        </div>
        <Button onClick={() => setIsConnectOpen(true)}>
          <Plus className="h-4 w-4 mr-2" />
          Connect Account
        </Button>
      </header>

      {/* Content */}
      <div className="flex-1 overflow-auto p-6">
        {accounts.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-center">
            <div className="h-16 w-16 rounded-full bg-primary/10 flex items-center justify-center mb-4">
              <Mail className="h-8 w-8 text-primary" />
            </div>
            <h2 className="text-xl font-semibold mb-2">No accounts connected</h2>
            <p className="text-muted-foreground mb-4 max-w-md">
              Connect your Gmail account to start searching, drafting, and
              automating your emails.
            </p>
            <Button onClick={() => setIsConnectOpen(true)}>
              <Plus className="h-4 w-4 mr-2" />
              Connect Gmail
            </Button>
          </div>
        ) : (
          <div className="max-w-2xl mx-auto space-y-4">
            {accounts.map((account) => (
              <div
                key={account.id}
                className="border rounded-lg p-4 bg-card"
              >
                <div className="flex items-start justify-between gap-4">
                  <div className="flex items-start gap-4">
                    <div className="h-12 w-12 rounded-full bg-primary/10 flex items-center justify-center">
                      <Mail className="h-6 w-6 text-primary" />
                    </div>
                    <div>
                      <div className="flex items-center gap-2">
                        <h3 className="font-semibold">{account.email}</h3>
                        {getStatusIcon(account.status)}
                      </div>
                      <p className="text-sm text-muted-foreground capitalize">
                        {account.provider}
                      </p>
                      <div className="flex items-center gap-4 mt-2 text-xs text-muted-foreground">
                        <span>{account.emailCount.toLocaleString()} emails indexed</span>
                        <span>Last synced: {formatLastSync(account.lastSync)}</span>
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-2">
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => handleSync(account.id)}
                      disabled={account.status === "syncing"}
                      title="Sync now"
                    >
                      <RefreshCw
                        className={cn(
                          "h-4 w-4",
                          account.status === "syncing" && "animate-spin"
                        )}
                      />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => setResetAccount(account)}
                      title="Reset & re-sync"
                    >
                      <RotateCcw className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      className="text-destructive hover:text-destructive"
                      onClick={() => setDeleteAccount(account)}
                      title="Remove account"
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

      {/* Connect Account Dialog */}
      <Dialog open={isConnectOpen} onOpenChange={setIsConnectOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Connect Email Account</DialogTitle>
            <DialogDescription>
              Connect your Gmail account to enable email search and automation.
            </DialogDescription>
          </DialogHeader>

          <div className="py-6">
            <Button
              className="w-full h-12"
              variant="outline"
              disabled={isConnecting}
              onClick={async () => {
                // #region agent log
                fetch('http://127.0.0.1:7242/ingest/c5a82b61-2e50-43d3-873c-c6a13042ff48',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({location:'AccountsPage.tsx:connectGmail:entry',message:'Gmail connect button clicked',data:{},timestamp:Date.now(),sessionId:'debug-session',runId:'run1',hypothesisId:'A'})}).catch(()=>{});
                // #endregion

                setIsConnecting(true);
                try {
                  // #region agent log
                  fetch('http://127.0.0.1:7242/ingest/c5a82b61-2e50-43d3-873c-c6a13042ff48',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({location:'AccountsPage.tsx:connectGmail:before_invoke',message:'Calling connect_gmail command',data:{},timestamp:Date.now(),sessionId:'debug-session',runId:'run1',hypothesisId:'A'})}).catch(()=>{});
                  // #endregion

                  const authUrl = await accountApi.connectGmail();

                  // #region agent log
                  fetch('http://127.0.0.1:7242/ingest/c5a82b61-2e50-43d3-873c-c6a13042ff48',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({location:'AccountsPage.tsx:connectGmail:after_invoke',message:'Received auth URL',data:{url_length:authUrl.length,has_url:!!authUrl},timestamp:Date.now(),sessionId:'debug-session',runId:'run1',hypothesisId:'A'})}).catch(()=>{});
                  // #endregion

                  // Open browser with auth URL
                  await open(authUrl);

                  // #region agent log
                  fetch('http://127.0.0.1:7242/ingest/c5a82b61-2e50-43d3-873c-c6a13042ff48',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({location:'AccountsPage.tsx:connectGmail:browser_opened',message:'Browser opened successfully',data:{},timestamp:Date.now(),sessionId:'debug-session',runId:'run1',hypothesisId:'A'})}).catch(()=>{});
                  // #endregion

                  toast({
                    title: "Authorization required",
                    description: "Please complete the authorization in your browser, then return here.",
                  });
                  setIsConnectOpen(false);
                } catch (error: any) {
                  // #region agent log
                  fetch('http://127.0.0.1:7242/ingest/c5a82b61-2e50-43d3-873c-c6a13042ff48',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({location:'AccountsPage.tsx:connectGmail:error',message:'Error connecting Gmail',data:{error:error?.message||String(error)},timestamp:Date.now(),sessionId:'debug-session',runId:'run1',hypothesisId:'B'})}).catch(()=>{});
                  // #endregion

                  const errorMsg = error?.message || "Failed to connect Gmail account. Please check your OAuth configuration.";
                  
                  // Check if it's a configuration error and provide helpful message
                  if (errorMsg.includes("OAuth credentials not configured")) {
                    toast({
                      title: "OAuth Setup Required",
                      description: "Gmail OAuth credentials are not configured. To set up: 1) Get credentials from Google Cloud Console, 2) Save as ~/Library/Application Support/MailAgent/config/client_secret.json, or 3) Set GMAIL_CLIENT_ID and GMAIL_CLIENT_SECRET environment variables. See docs/SETUP.md for details.",
                      variant: "destructive",
                      duration: 10000,
                    });
                  } else {
                    toast({
                      title: "Connection failed",
                      description: errorMsg,
                      variant: "destructive",
                    });
                  }
                } finally {
                  setIsConnecting(false);
                }
              }}
            >
              {isConnecting ? (
                <>
                  <Loader2 className="h-5 w-5 mr-2 animate-spin" />
                  Connecting...
                </>
              ) : (
                <>
                  <Mail className="h-5 w-5 mr-2" />
                  Continue with Gmail
                </>
              )}
            </Button>
            <p className="text-xs text-muted-foreground text-center mt-4">
              You'll be redirected to Google to authorize access to your email.
              We only request read and send permissions.
            </p>
          </div>
        </DialogContent>
      </Dialog>

      {/* Delete Confirmation */}
      <AlertDialog open={!!deleteAccount} onOpenChange={() => setDeleteAccount(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Remove account?</AlertDialogTitle>
            <AlertDialogDescription>
              This will remove {deleteAccount?.email} and delete all synced emails
              and indexed data. This action cannot be undone.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              onClick={handleDelete}
              className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
            >
              Remove Account
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      {/* Reset Confirmation */}
      <AlertDialog open={!!resetAccount} onOpenChange={() => setResetAccount(null)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Reset account data?</AlertDialogTitle>
            <AlertDialogDescription>
              This will delete all synced emails and indexed data for{" "}
              {resetAccount?.email} and start a fresh sync. This may take a while
              depending on the number of emails.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction onClick={handleReset}>
              Reset & Re-sync
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}
