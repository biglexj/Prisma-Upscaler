import { invoke } from "@tauri-apps/api/core";
import { AIModel, ServerHealth } from "./types";

export const DEFAULT_MODELS: AIModel[] = [
  {
    id: "realesrgan-x4plus-anime",
    name: "Arte Digital / Anime",
    description: "Ideal para ilustraciones digitales, anime, dibujos y líneas claras.",
    scales: [2, 3, 4],
    category: "anime",
  },
  {
    id: "realesrgan-x4plus",
    name: "Fotografía General",
    description: "Modelo principal para fotos del mundo real con reducción de ruido.",
    scales: [2, 3, 4],
    category: "photo",
  },
  {
    id: "ultrasharp",
    name: "UltraSharp",
    description: "Acentuación agresiva de nitidez y micro-detalles en bordes.",
    scales: [4],
    category: "sharp",
  },
  {
    id: "remacri",
    name: "Remacri",
    description: "Restaura texturas y grano con alta fidelidad en imágenes comprimidas.",
    scales: [4],
    category: "restore",
  },
  {
    id: "ultramix_balanced",
    name: "UltraMix Balanced",
    description: "Equilibrio suave entre eliminación de ruido y retención de detalle.",
    scales: [4],
    category: "photo",
  },
];

export async function checkServerHealth(serverUrl: string): Promise<ServerHealth> {
  const cleanUrl = serverUrl.trim().replace(/\/+$/, "");
  const controller = new AbortController();
  const timeoutId = setTimeout(() => controller.abort(), 4000);

  try {
    const res = await fetch(`${cleanUrl}/health`, { signal: controller.signal });
    clearTimeout(timeoutId);
    if (!res.ok) {
      throw new Error(`HTTP ${res.status}`);
    }
    return await res.json();
  } catch {
    clearTimeout(timeoutId);
    return {
      status: "offline",
      service: "prisma-upscaler-server",
      version: "0.1.0",
      gpu_id: 0,
      active_jobs: 0,
      max_concurrency: 1,
      engine_ready: false,
      models_ready: false,
    };
  }
}

export async function upscaleFileWithServer(
  serverUrl: string,
  filePath: string,
  scale: number,
  model: string,
  token?: string,
  customOutputDir?: string | null
): Promise<{ outputPath: string; durationSecs: number; imageBlob: Blob }> {
  const cleanUrl = serverUrl.trim().replace(/\/+$/, "");
  const startTime = performance.now();

  // 1. Obtener datos de la imagen local
  const dataUrl: string = await invoke("read_image_data_url", { filePath });
  const response = await fetch(dataUrl);
  const blob = await response.blob();

  // 2. Extraer nombre de archivo
  const fileName = filePath.split(/[\\/]/).pop() || "image.png";

  // 3. Crear formulario Multipart
  const formData = new FormData();
  formData.append("image", blob, fileName);
  formData.append("scale", scale.toString());
  formData.append("model", model);

  const headers: Record<string, string> = {};
  if (token && token.trim().length > 0) {
    headers["X-Prisma-Token"] = token.trim();
  }

  // 4. Inferencia en el servidor remoto
  const upscaleRes = await fetch(`${cleanUrl}/api/v1/upscale`, {
    method: "POST",
    headers,
    body: formData,
  });

  if (!upscaleRes.ok) {
    const errorText = await upscaleRes.text().catch(() => "");
    throw new Error(`Fallo del servidor [${upscaleRes.status}]: ${errorText || upscaleRes.statusText}`);
  }

  const resultBlob = await upscaleRes.blob();
  const arrayBuffer = await resultBlob.arrayBuffer();
  const bytes = Array.from(new Uint8Array(arrayBuffer));

  // 5. Determinar ruta de salida
  let outputPath: string;
  const dotIndex = fileName.lastIndexOf(".");
  const stem = dotIndex > 0 ? fileName.substring(0, dotIndex) : fileName;
  const ext = dotIndex > 0 ? fileName.substring(dotIndex + 1) : "png";
  const outputFileName = `${stem}_upscaled_${scale}x.${ext}`;

  if (customOutputDir) {
    const sep = customOutputDir.includes("/") ? "/" : "\\";
    outputPath = `${customOutputDir.replace(/[\\/]+$/, "")}${sep}${outputFileName}`;
  } else {
    const parentDir = filePath.substring(0, Math.max(filePath.lastIndexOf("\\"), filePath.lastIndexOf("/")));
    const sep = filePath.includes("/") ? "/" : "\\";
    outputPath = `${parentDir}${sep}${outputFileName}`;
  }

  // 6. Guardar en disco mediante Tauri
  await invoke("save_upscaled_file", {
    outputPath,
    imageBytes: bytes,
  });

  const durationSecs = (performance.now() - startTime) / 1000;

  return {
    outputPath,
    durationSecs,
    imageBlob: resultBlob,
  };
}
