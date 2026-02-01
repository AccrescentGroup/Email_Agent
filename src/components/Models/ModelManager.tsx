import { useState, useEffect } from "react";
import {
  Sparkles,
  Download,
  Check,
  Loader2,
  AlertCircle,
  HardDrive,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Progress } from "@/components/ui/progress";
import { cn } from "@/lib/utils";

interface Model {
  id: string;
  name: string;
  size: string;
  downloaded: boolean;
}

interface ModelManagerProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSelectModel: (modelId: string) => void;
  selectedModel?: string;
}

// Mock data - will be replaced with actual Tauri API calls
const AVAILABLE_MODELS: Model[] = [
  { id: "llama3.2:3b", name: "Llama 3.2 3B", size: "2.0 GB", downloaded: true },
  { id: "llama3.2:1b", name: "Llama 3.2 1B", size: "1.3 GB", downloaded: false },
  { id: "mistral:7b", name: "Mistral 7B", size: "4.1 GB", downloaded: false },
  { id: "phi3:mini", name: "Phi-3 Mini", size: "2.3 GB", downloaded: false },
  { id: "nomic-embed-text", name: "Nomic Embed Text", size: "274 MB", downloaded: true },
];

export function ModelManager({
  open,
  onOpenChange,
  onSelectModel,
  selectedModel,
}: ModelManagerProps) {
  const [models, setModels] = useState<Model[]>(AVAILABLE_MODELS);
  const [downloadingModel, setDownloadingModel] = useState<string | null>(null);
  const [downloadProgress, setDownloadProgress] = useState(0);
  const [ollamaAvailable, setOllamaAvailable] = useState(true);

  const handleDownload = async (modelId: string) => {
    setDownloadingModel(modelId);
    setDownloadProgress(0);

    // Simulate download progress
    const interval = setInterval(() => {
      setDownloadProgress((prev) => {
        if (prev >= 100) {
          clearInterval(interval);
          setDownloadingModel(null);
          setModels((prev) =>
            prev.map((m) =>
              m.id === modelId ? { ...m, downloaded: true } : m
            )
          );
          return 100;
        }
        return prev + 10;
      });
    }, 500);
  };

  const handleSelect = (model: Model) => {
    if (model.downloaded) {
      onSelectModel(model.id);
      onOpenChange(false);
    } else {
      handleDownload(model.id);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Sparkles className="h-5 w-5" />
            Model Manager
          </DialogTitle>
          <DialogDescription>
            Select a model for chat. Models run locally using Ollama.
          </DialogDescription>
        </DialogHeader>

        {!ollamaAvailable && (
          <div className="flex items-center gap-2 p-3 rounded-lg bg-destructive/10 text-destructive text-sm">
            <AlertCircle className="h-4 w-4" />
            <span>
              Ollama is not running. Please start Ollama to use AI features.
            </span>
          </div>
        )}

        <div className="space-y-2 max-h-[400px] overflow-auto">
          {models.map((model) => {
            const isSelected = selectedModel === model.id;
            const isDownloading = downloadingModel === model.id;

            return (
              <div
                key={model.id}
                className={cn(
                  "flex items-center justify-between p-3 rounded-lg border transition-colors cursor-pointer",
                  isSelected && "border-primary bg-primary/5",
                  !isSelected && "hover:bg-accent"
                )}
                onClick={() => handleSelect(model)}
              >
                <div className="flex items-center gap-3">
                  <div
                    className={cn(
                      "h-10 w-10 rounded-full flex items-center justify-center",
                      model.downloaded
                        ? "bg-green-500/10 text-green-500"
                        : "bg-muted text-muted-foreground"
                    )}
                  >
                    {model.downloaded ? (
                      <Check className="h-5 w-5" />
                    ) : (
                      <Download className="h-5 w-5" />
                    )}
                  </div>
                  <div>
                    <p className="font-medium">{model.name}</p>
                    <p className="text-sm text-muted-foreground flex items-center gap-1">
                      <HardDrive className="h-3 w-3" />
                      {model.size}
                    </p>
                  </div>
                </div>

                <div className="flex items-center gap-2">
                  {isDownloading ? (
                    <div className="flex items-center gap-2">
                      <Loader2 className="h-4 w-4 animate-spin" />
                      <span className="text-sm">{downloadProgress}%</span>
                    </div>
                  ) : model.downloaded ? (
                    isSelected ? (
                      <span className="text-sm text-primary font-medium">
                        Selected
                      </span>
                    ) : (
                      <Button variant="ghost" size="sm">
                        Select
                      </Button>
                    )
                  ) : (
                    <Button variant="outline" size="sm">
                      <Download className="h-4 w-4 mr-2" />
                      Download
                    </Button>
                  )}
                </div>
              </div>
            );
          })}
        </div>

        {downloadingModel && (
          <div className="space-y-2">
            <div className="flex items-center justify-between text-sm">
              <span>Downloading model...</span>
              <span>{downloadProgress}%</span>
            </div>
            <Progress value={downloadProgress} className="h-2" />
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
