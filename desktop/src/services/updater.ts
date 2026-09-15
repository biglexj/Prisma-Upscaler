import { UpdateRelease, GITHUB_REPO, APP_VERSION } from "./types";

/**
 * Comprueba si la versión remota es estrictamente más reciente que la local
 * utilizando comparación SemVer por segmentos numéricos.
 */
export function isNewerVersion(current: string, remote: string): boolean {
  const parseParts = (v: string) =>
    v
      .replace(/^v/i, "")
      .split(".")
      .map((part) => {
        const num = parseInt(part.replace(/\D.*$/, ""), 10);
        return isNaN(num) ? 0 : num;
      });

  const currentParts = parseParts(current);
  const remoteParts = parseParts(remote);
  const maxLen = Math.max(currentParts.length, remoteParts.length);

  for (let i = 0; i < maxLen; i++) {
    const c = currentParts[i] ?? 0;
    const r = remoteParts[i] ?? 0;
    if (r > c) return true;
    if (c > r) return false;
  }
  return false;
}

/**
 * Sanitización canónica del Markdown de release según el estándar de Core Docs:
 * Elimina marcas excesivas de Markdown, convierte listas en viñetas limpias ('• ')
 * y suprime volcados técnicos o rutas absolutas.
 */
export function renderCleanReleaseNotes(rawMarkdown: string): string {
  if (!rawMarkdown || !rawMarkdown.trim()) return "Notas de versión no disponibles.";

  return rawMarkdown
    .split("\n")
    .map((line) => {
      let clean = line.trim();
      // Eliminar prefijos de títulos markdown (# ## ###)
      clean = clean.replace(/^#+\s*/, "");
      // Eliminar negritas y cursivas
      clean = clean.replace(/\*\*(.*?)\*\*/g, "$1");
      clean = clean.replace(/_(.*?)_/g, "$1");
      // Convertir listas markdown a viñetas limpias
      if (clean.startsWith("- ") || clean.startsWith("* ")) {
        clean = "• " + clean.substring(2);
      }
      // Limpiar etiquetas html
      clean = clean.replace(/<[^>]*>/g, "");
      return clean;
    })
    .filter((line) => line.length > 0)
    .join("\n\n");
}

/**
 * Consulta la API oficial de GitHub Releases para comprobar si existe una actualización.
 */
export async function checkForUpdates(
  currentVersion: string = APP_VERSION,
  repo: string = GITHUB_REPO
): Promise<UpdateRelease | null> {
  const url = `https://api.github.com/repos/${repo}/releases/latest`;
  const response = await fetch(url, {
    headers: {
      Accept: "application/vnd.github.v3+json",
    },
  });

  if (!response.ok) {
    if (response.status === 404) {
      // Repositorio aún sin releases publicadas en GitHub
      return null;
    }
    throw new Error(`Error ${response.status} al consultar actualizaciones de GitHub`);
  }

  const data = await response.json();
  const tagName: string = data.tag_name || "";
  const remoteVersion = tagName.replace(/^v/i, "").trim();

  if (!remoteVersion || !isNewerVersion(currentVersion, remoteVersion)) {
    return null;
  }

  // Buscar el asset .exe oficial en los assets publicados
  let downloadUrl = data.html_url || `https://github.com/${repo}/releases/latest`;
  if (Array.isArray(data.assets) && data.assets.length > 0) {
    const exeAsset = data.assets.find((asset: any) =>
      asset.name?.toLowerCase().endsWith(".exe")
    );
    if (exeAsset?.browser_download_url) {
      downloadUrl = exeAsset.browser_download_url;
    }
  }

  return {
    version: remoteVersion,
    downloadUrl,
    releasePageUrl: data.html_url || `https://github.com/${repo}/releases/tag/${tagName}`,
    body: data.body || "",
  };
}
