export interface AIModel {
  id: string;
  name: string;
  description: string;
  scales: number[];
  category?: "photo" | "anime" | "restore" | "sharp";
  aliases?: string[];
}

export interface ServerHealth {
  status: "ready" | "degraded" | "offline";
  service: string;
  version: string;
  gpu_id: number;
  active_jobs: number;
  max_concurrency: number;
  engine_ready: boolean;
  models_ready: boolean;
}

export interface BatchItem {
  id: string;
  filePath: string;
  fileName: string;
  status: "pending" | "processing" | "done" | "error";
  durationSecs?: number;
  errorMessage?: string;
  outputPath?: string;
}

export interface UpscaleSettings {
  serverUrl: string;
  apiToken: string;
  scale: 2 | 3 | 4;
  model: string;
  outputFolder: string | null; // null = same directory
}
