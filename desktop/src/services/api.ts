import { invoke } from "@tauri-apps/api/core";
import { AIModel, ServerHealth, LocalEngineInfo, OptionalCommunityModel, APP_VERSION } from "./types";
import { buildOutputStem, getSavedNameTemplate } from "./naming";

/**
 * Los 5 modelos iniciales predeterminados oficiales:
 * 1. Arte Digital / Anime 4x (realesrgan-x4plus-anime)
 * 2. Fotografía General 4x (realesrgan-x4plus)
 * 3. UltraSharp 4x (ultrasharp)
 * 4. Remacri 4x (remacri)
 * 5. UltraMix Balanced 4x (ultramix_balanced)
 * Todos con soporte de escalas 2x, 3x y 4x mediante inferencia nativa y remuestreo Lanczos3.
 */
export const DEFAULT_MODELS: AIModel[] = [
  { id: "nis", engine: "nis", name: "NVIDIA Image Scaling", description: "Escalado espacial y enfoque. Compatible con NVIDIA, AMD e Intel; no utiliza IA.", scales: [1,2,3,4], category: "general", arch: "NIS · GPU" },
  { id: "fsr1", engine: "fsr1", name: "AMD FidelityFX FSR 1", description: "Escalado de bordes EASU y enfoque RCAS de AMD. Compatible con NVIDIA, AMD e Intel; no utiliza IA.", scales: [1,2,3,4], category: "general", arch: "FSR 1 · GPU" },
  {
    id: "realesrgan-x4plus-anime",
    name: "RealESRGAN Anime 4x (Arte Digital)",
    description: "Modelo insignia para ilustraciones digitales, anime, dibujos 2D y líneas nítidas sin artefactos de compresión.",
    scales: [2, 3, 4],
    category: "anime",
    arch: "RRDBNet",
  },
  {
    id: "realesrgan-x4plus",
    name: "RealESRGAN Photo 4x (Fotografía Real)",
    description: "Modelo insignia para fotos del mundo real con reducción de ruido digital y retención de color.",
    scales: [2, 3, 4],
    category: "photo",
    arch: "RRDBNet",
  },
  {
    id: "ultrasharp",
    name: "UltraSharp 4x",
    description: "Acentuación agresiva de nitidez y micro-detalles en bordes de alta frecuencia y texturas.",
    scales: [2, 3, 4],
    category: "sharp",
    arch: "RRDBNet",
  },
  {
    id: "remacri",
    name: "Remacri 4x",
    description: "Restaura texturas y grano con ultra-alta fidelidad en imágenes comprimidas o degradadas.",
    scales: [2, 3, 4],
    category: "restore",
    arch: "RRDBNet",
  },
  {
    id: "ultramix_balanced",
    name: "UltraMix Balanced 4x",
    description: "Equilibrio suave entre eliminación de ruido y retención de detalles finos sin sobre-enfocar.",
    scales: [2, 3, 4],
    category: "photo",
    arch: "RRDBNet",
  },

];

export const DLSS_NR_MODEL: AIModel = { id: "dlss-nr", engine: "dlss-nr", name: "DLSS Neural Rendering (experimental)", description: "Requiere Visual Enhancer externo en Windows y una RTX compatible. La inicialización del runtime determina la disponibilidad real.", scales: [1], category: "general", arch: "Visual Enhancer externo" };
export const RTX_VIDEO_MODEL: AIModel = { id: "rtx-video", engine: "rtx-video", name: "RTX Video Super Resolution", description: "Escalado con IA mediante Visual Enhancer externo en Windows y NVIDIA RTX. Requiere validar su runtime.", scales: [1,2,3,4], category: "general", arch: "Visual Enhancer externo" };

/**
 * Catálogo de modelos opcionales recomendados de la comunidad.
 * Se ofrecen como enlaces directos (OpenModelDB, Hugging Face) y descarga bajo demanda en 1-clic.
 */
export const OPTIONAL_COMMUNITY_MODELS: OptionalCommunityModel[] = [
  {
    id: "siax_anime",
    name: "NMKD Siax Anime 4x",
    description: "Red profunda RRDBNet de alta capacidad representacional para trazos nítidos y sin ruido.",
    scales: [2, 3, 4],
    category: "anime",
    arch: "RRDBNet (NCNN)",
    sourceUrl: "https://openmodeldb.info/models/4x-NMKD-Siax-200k",
    sourceName: "OpenModelDB",
    paramUrl: "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.param",
    binUrl: "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.bin",
    sizeMb: 66.8,
  },
  {
    id: "animesharp",
    name: "AnimeSharp V4",
    description: "Modelo de alta fidelidad para trazos anime cristalinos y texturas limpias.",
    scales: [2, 3, 4],
    category: "anime",
    arch: "ESRGAN / NCNN Vulkan",
    sourceUrl: "https://huggingface.co/Kim2091/AnimeSharp",
    sourceName: "Hugging Face",
    paramUrl: "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.param",
    binUrl: "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.bin",
    sizeMb: 33.4,
  },
  {
    id: "realesr-animevideov3-x4",
    name: "RealESR AnimeVideo v3",
    description: "Arquitectura compacta SRVGGNet de 1.25 MB optimizada para alta velocidad de frames y animación.",
    scales: [2, 3, 4],
    category: "compact",
    arch: "SRVGGNet",
    sourceUrl: "https://github.com/xinntao/Real-ESRGAN",
    sourceName: "Real-ESRGAN GitHub",
    paramUrl: "https://raw.githubusercontent.com/xinntao/Real-ESRGAN/master/weights/realesr-animevideov3-x4.param",
    binUrl: "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesr-animevideov3-x4.bin",
    sizeMb: 1.25,
  },
];

export function syncModelsWithLocalEngine(
  baseModels: AIModel[],
  localEngine?: LocalEngineInfo | null
): AIModel[] {
  if (!localEngine) return baseModels;

  const result = [...baseModels];
  const knownIds = new Set(result.map((m) => m.id));

  // Mapa de búsqueda rápida de metadatos para modelos comunitarios conocidos
  const optionalMap = new Map<string, OptionalCommunityModel>();
  for (const opt of OPTIONAL_COMMUNITY_MODELS) {
    optionalMap.set(opt.id.toLowerCase(), opt);
  }

  // IDs de variantes nativas ya cubiertas por entradas multi-escala en DEFAULT_MODELS.
  const absorbedVariants = new Set([
    "realesr-animevideov3-x2",
    "realesr-animevideov3-x3",
    "2x-animesharpv4_rcan_fp16_op17",
    "2x-animesharpv4",
  ]);

  const allDetected = [
    ...(localEngine.models || []),
    ...(localEngine.onnx_models || []),
  ];

  for (const modelId of allDetected) {
    const lower = modelId.toLowerCase();
    if (knownIds.has(modelId) || absorbedVariants.has(lower)) continue;

    // Absorber dinámicamente cualquier variante x1/x2/x3 de animevideov3
    const isAbsorbedDynamic =
      lower.includes("animevideov3") && modelId !== "realesr-animevideov3-x4";
    if (isAbsorbedDynamic) continue;

    // Si coincide con un modelo opcional conocido, usar su definición enriquecida
    const knownOpt = optionalMap.get(lower);
    if (knownOpt) {
      result.push({
        id: knownOpt.id,
        name: knownOpt.name,
        description: knownOpt.description,
        scales: knownOpt.scales,
        category: knownOpt.category,
        arch: knownOpt.arch,
      });
      knownIds.add(knownOpt.id);
      continue;
    }

    // Clasificación heurística para otros modelos importados manualmente
    const isAnime = lower.includes("anime") || lower.includes("siax") || lower.includes("draw");
    const isPhoto = lower.includes("photo") || lower.includes("foto") || lower.includes("real");
    const isSharp = lower.includes("sharp");
    const isRestore = lower.includes("remacri") || lower.includes("restore");
    const isVideo = lower.includes("video") || lower.includes("compact");

    let category: AIModel["category"] = "general";
    if (isAnime) category = "anime";
    else if (isPhoto) category = "photo";
    else if (isSharp) category = "sharp";
    else if (isRestore) category = "restore";
    else if (isVideo) category = "compact";

    const is2xOnly = lower.startsWith("2x-") || lower.includes("_2x") || lower.endsWith("-x2");
    const availableScales = is2xOnly ? [2] : [2, 3, 4];

    const cleanName = modelId
      .replace(/^2x-?/i, "")
      .replace(/[_-]/g, " ")
      .trim();

    result.push({
      id: modelId,
      name: cleanName || modelId,
      description: `Modelo neuronal importado localmente (${modelId}).`,
      scales: availableScales,
      category,
      arch: lower.includes("onnx") ? "ONNX DirectML" : "NCNN Vulkan",
    });
    knownIds.add(modelId);
  }

  return result;
}

export function isLocalAddress(url: string): boolean {
  return url.includes("localhost") || url.includes("127.0.0.1") || url.includes("::1");
}

export async function checkLocalEngine(): Promise<LocalEngineInfo> {
  try {
    return await invoke<LocalEngineInfo>("check_local_engine");
  } catch (err) {
    console.error("Error al comprobar motor local:", err);
    return {
      installed: false,
      engine_dir: "",
      binary_path: "",
      models_dir: "",
      models: [],
    };
  }
}

export async function installLocalEngine(): Promise<LocalEngineInfo> {
  return await invoke<LocalEngineInfo>("install_local_engine");
}

export async function downloadOptionalModel(modelId: string): Promise<LocalEngineInfo> {
  return await invoke<LocalEngineInfo>("download_optional_model", { modelId });
}

export async function checkServerHealth(serverUrl: string): Promise<ServerHealth> {
  const cleanUrl = serverUrl.trim().replace(/\/+$/, "");
  const controller = new AbortController();
  const timeoutId = setTimeout(() => controller.abort(), 3000);

  try {
    const res = await fetch(`${cleanUrl}/health`, { signal: controller.signal });
    clearTimeout(timeoutId);
    if (!res.ok) {
      throw new Error(`HTTP ${res.status}`);
    }
    const data = await res.json();
    return { ...data, is_local_engine: false };
  } catch {
    clearTimeout(timeoutId);
    // Si la dirección es local (localhost), verificamos el motor nativo de la PC
    if (isLocalAddress(cleanUrl)) {
      const local = await checkLocalEngine();
      if (local.installed || (local.spatial_devices?.length ?? 0) > 0) {
        return {
          status: "ready",
          service: "prisma-upscaler-local",
          version: APP_VERSION,
          gpu_id: 0,
          active_jobs: 0,
          max_concurrency: 1,
          engine_ready: local.installed,
          models_ready: local.installed,
          engines: [
            { id: "nis", available: (local.spatial_devices?.length ?? 0) > 0, scales: [1,2,3,4] },
            { id: "fsr1", available: (local.spatial_devices?.length ?? 0) > 0, scales: [1,2,3,4] },
            { id: "dlss-nr", available: !!local.visual_enhancer_configured, scales: [1] },
            { id: "rtx-video", available: !!local.visual_enhancer_configured, scales: [1,2,3,4] },
          ],
          is_local_engine: true,
        };
      }
      return {
        status: "offline",
        service: "prisma-upscaler-local",
        version: APP_VERSION,
        gpu_id: 0,
        active_jobs: 0,
        max_concurrency: 1,
        engine_ready: false,
        models_ready: false,
        is_local_engine: true,
      };
    }

    return {
      status: "offline",
      service: "prisma-upscaler-server",
      version: APP_VERSION,
      gpu_id: 0,
      active_jobs: 0,
      max_concurrency: 1,
      engine_ready: false,
      models_ready: false,
      is_local_engine: false,
    };
  }
}

export async function upscaleFile(
  serverUrl: string,
  filePath: string,
  scale: number,
  model: string,
  token?: string,
  customOutputDir?: string | null
): Promise<{ outputPath: string; durationSecs: number; imageBlob?: Blob }> {
  const cleanUrl = serverUrl.trim().replace(/\/+$/, "");

  // Si estamos en modo "Esta PC" y el motor local está instalado, ejecutamos directamente en nativo
  if (isLocalAddress(cleanUrl)) {
    const local = await checkLocalEngine().catch(() => null);
    if (local && (local.installed || ["nis","fsr1","dlss-nr","rtx-video"].includes(model))) {
      const originalName = filePath.split(/[\\/]/).pop() || "imagen";
      const originalDot = originalName.lastIndexOf(".");
      const originalStem = originalDot > 0 ? originalName.substring(0, originalDot) : originalName;
      const res = await invoke<{ output_path: string; duration_secs: number }>("upscale_local_native", {
        inputPath: filePath,
        scale,
        model,
        customOutputDir: customOutputDir || null,
        outputStem: buildOutputStem(getSavedNameTemplate(), {
          nombre: originalStem,
          escala: scale,
          modelo: model,
        }),
      });

      return {
        outputPath: res.output_path,
        durationSecs: res.duration_secs,
      };
    }
  }

  // En caso de servidor remoto o motor local gestionado vía daemon HTTP
  return await upscaleFileWithServer(serverUrl, filePath, scale, model, token, customOutputDir);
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

  // 1. Extraer nombre de archivo y tipo MIME
  const fileName = filePath.split(/[\\/]/).pop() || "image.png";
  const dotIndex = fileName.lastIndexOf(".");
  const ext = dotIndex > 0 ? fileName.substring(dotIndex + 1).toLowerCase() : "png";
  const mime =
    ext === "jpg" || ext === "jpeg"
      ? "image/jpeg"
      : ext === "webp"
      ? "image/webp"
      : ext === "bmp"
      ? "image/bmp"
      : "image/png";

  // 2. Obtener datos de la imagen local como blob binario nativo
  let blob: Blob;
  try {
    const rawBytes: number[] = await invoke("read_image_bytes", { filePath });
    blob = new Blob([new Uint8Array(rawBytes)], { type: mime });
  } catch {
    // Fallback de contingencia mediante data URL
    const dataUrl: string = await invoke("read_image_data_url", { filePath });
    const response = await fetch(dataUrl);
    blob = await response.blob();
  }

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
    if (upscaleRes.status === 413) {
      throw new Error(`La imagen supera el límite de tamaño permitido por el servidor (100MB).`);
    }
    throw new Error(`Fallo del servidor [${upscaleRes.status}]: ${errorText || upscaleRes.statusText}`);
  }

  const resultBlob = await upscaleRes.blob();
  const arrayBuffer = await resultBlob.arrayBuffer();
  const bytes = Array.from(new Uint8Array(arrayBuffer));

  // 5. Determinar ruta de salida
  let outputPath: string;
  const stem = dotIndex > 0 ? fileName.substring(0, dotIndex) : fileName;
  const outputFileName = `${buildOutputStem(getSavedNameTemplate(), {
    nombre: stem,
    escala: scale,
    modelo: model,
  })}.png`;

  if (customOutputDir) {
    const sep = customOutputDir.includes("/") ? "/" : "\\";
    outputPath = `${customOutputDir.replace(/[\\/]+$/, "")}${sep}${outputFileName}`;
  } else {
    const parentDir = filePath.substring(0, Math.max(filePath.lastIndexOf("\\"), filePath.lastIndexOf("/")));
    const isTemp = !parentDir || filePath.toLowerCase().includes("temp") || filePath.toLowerCase().includes("prisma_upscaler");
    
    if (isTemp) {
      const defaultDir = await invoke<string>("get_default_output_dir").catch(() => "");
      if (defaultDir) {
        const sep = defaultDir.includes("/") ? "/" : "\\";
        outputPath = `${defaultDir.replace(/[\\/]+$/, "")}${sep}${outputFileName}`;
      } else {
        const sep = filePath.includes("/") ? "/" : "\\";
        outputPath = `${parentDir || "."}${sep}${outputFileName}`;
      }
    } else {
      const sep = filePath.includes("/") ? "/" : "\\";
      outputPath = `${parentDir}${sep}${outputFileName}`;
    }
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
