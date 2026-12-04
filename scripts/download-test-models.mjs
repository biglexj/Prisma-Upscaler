import fs from "fs";
import path from "path";
import { pipeline } from "stream/promises";
import { fileURLToPath } from "node:url";

const MODELS_DIR = fileURLToPath(new URL("../engine/models/", import.meta.url));

if (!fs.existsSync(MODELS_DIR)) {
  fs.mkdirSync(MODELS_DIR, { recursive: true });
}

const downloads = [
  // UltraSharp
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.param",
    dest: path.join(MODELS_DIR, "ultrasharp.param"),
  },
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.bin",
    dest: path.join(MODELS_DIR, "ultrasharp.bin"),
  },
  // Remacri
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.param",
    dest: path.join(MODELS_DIR, "remacri.param"),
  },
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.bin",
    dest: path.join(MODELS_DIR, "remacri.bin"),
  },
  // UltraMix Balanced
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.param",
    dest: path.join(MODELS_DIR, "ultramix_balanced.param"),
  },
  {
    url: "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.bin",
    dest: path.join(MODELS_DIR, "ultramix_balanced.bin"),
  },
  // NMKD Siax (uno de los mejores modelos de Anime en existencia para NCNN)
  {
    url: "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.param",
    dest: path.join(MODELS_DIR, "siax_anime.param"),
  },
  {
    url: "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.bin",
    dest: path.join(MODELS_DIR, "siax_anime.bin"),
  },
  // AnimeSharp (Kim2091) NCNN Vulkan
  {
    url: "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.param",
    dest: path.join(MODELS_DIR, "animesharp.param"),
  },
  {
    url: "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.bin",
    dest: path.join(MODELS_DIR, "animesharp.bin"),
  },
];

async function downloadFile(url, dest) {
  const filename = path.basename(dest);
  if (fs.existsSync(dest) && fs.statSync(dest).size > 1000) {
    console.log(`[SKIP] ${filename} ya existe (${(fs.statSync(dest).size / (1024 * 1024)).toFixed(2)} MB)`);
    return;
  }

  console.log(`[DOWNLOAD] Descargando ${filename}...`);
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`Error ${res.status} al descargar ${url}`);
  }

  const fileStream = fs.createWriteStream(dest);
  // @ts-ignore
  await pipeline(res.body, fileStream);
  const sizeMb = (fs.statSync(dest).size / (1024 * 1024)).toFixed(2);
  console.log(`[OK] ${filename} guardado exitosamente (${sizeMb} MB)`);
}

async function main() {
  console.log("Iniciando descarga de modelos en:", MODELS_DIR);
  for (const item of downloads) {
    try {
      await downloadFile(item.url, item.dest);
    } catch (err) {
      console.error(`Error con ${item.dest}:`, err.message);
    }
  }
  console.log("¡Descargas concluidas!");
}

main();
