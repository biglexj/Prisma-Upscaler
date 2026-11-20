export interface AIModel {
  engine?: "ncnn" | "nis" | "fsr1" | "dlss-nr" | "rtx-video";
  id: string;
  name: string;
  description: string;
  scales: number[];
  category?: "photo" | "anime" | "restore" | "sharp" | "compact" | "general";
  arch?: string;
  aliases?: string[];
}

export interface OptionalCommunityModel {
  id: string;
  name: string;
  description: string;
  scales: number[];
  category: "photo" | "anime" | "restore" | "sharp" | "compact" | "general";
  arch: string;
  sourceUrl: string;
  sourceName: string;
  paramUrl: string;
  binUrl: string;
  sizeMb: number;
}

export interface ServerHealth {
  engines?: { id: string; available: boolean; scales: number[] }[];
  status: "ready" | "degraded" | "offline";
  service: string;
  version: string;
  gpu_id: number;
  active_jobs: number;
  max_concurrency: number;
  engine_ready: boolean;
  models_ready: boolean;
  is_local_engine?: boolean;
}

export interface LocalEngineInfo {
  spatial_devices?: string[];
  visual_enhancer_configured?: boolean;
  installed: boolean;
  engine_dir: string;
  binary_path: string;
  models_dir: string;
  models: string[];
  onnx_models?: string[];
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
  scale: 1 | 2 | 3 | 4;
  model: string;
  outputFolder: string | null; // null = same directory
}

export interface UpdateRelease {
  version: string;
  downloadUrl: string;
  releasePageUrl: string;
  body: string;
}

export const APP_VERSION = "2.0.0";
export const GITHUB_REPO = "biglexj/Prisma-Upscaler";
export const OFFICIAL_SITE_URL = "https://biglexj.com/desarrollo/prisma-upscaler";
export const DONATIONS_URL = "https://www.biglexj.com/donaciones";
export const BUYMEACOFFEE_URL = "https://buymeacoffee.com/biglexj";
export const AUTHOR_GITHUB_URL = "https://github.com/biglexj";
export const REPO_URL = "https://github.com/biglexj/Prisma-Upscaler";
export const OPENMODELDB_URL = "https://openmodeldb.info/";
export const HUGGINGFACE_URL = "https://huggingface.co/models?pipeline_tag=image-to-image&sort=trending";
export const DOCS_DEPLOYMENT_URL = "https://github.com/biglexj/prisma-upscaler/blob/main/docs/DEPLOYMENT_GUIDE.md";
export const DOCS_LOCAL_SETUP_URL = "https://github.com/biglexj/prisma-upscaler/blob/main/docs/DEPLOYMENT_GUIDE.md#modalidad-1-ejecución-100-local-tu-propia-pc";
export const DOCS_REMOTE_SETUP_URL = "https://github.com/biglexj/prisma-upscaler/blob/main/docs/DEPLOYMENT_GUIDE.md#modalidad-2-servidor-remoto--vps-en-la-nube";
