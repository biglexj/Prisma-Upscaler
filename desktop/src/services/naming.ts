/**
 * Nombre de los archivos reescalados.
 *
 * La plantilla admite tres marcadores:
 *   {nombre}  nombre original del archivo, sin extensión
 *   {escala}  número de mejora (2, 3, 4…)
 *   {modelo}  identificador del modelo o motor usado
 */
export const DEFAULT_NAME_TEMPLATE = "{nombre}-prisma-upscaler-x{escala}";

const STORAGE_KEY = "prisma_upscaler_name_template";
const INVALID_FILENAME_CHARS = /[<>:"/\\|?*\u0000-\u001f]/g;

export function getSavedNameTemplate(): string {
  try {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved && saved.trim()) return saved;
  } catch {
    // Ignore storage access failures.
  }
  return DEFAULT_NAME_TEMPLATE;
}

export function saveNameTemplate(template: string): void {
  try {
    const clean = template.trim();
    if (!clean || clean === DEFAULT_NAME_TEMPLATE) {
      localStorage.removeItem(STORAGE_KEY);
    } else {
      localStorage.setItem(STORAGE_KEY, clean);
    }
  } catch {
    // Ignore storage access failures.
  }
}

/** Nombre de archivo sin extensión, listo para usar en disco. */
export function buildOutputStem(
  template: string,
  values: { nombre: string; escala: number; modelo: string },
  fallbackTemplate: string = DEFAULT_NAME_TEMPLATE
): string {
  const render = (tpl: string) =>
    tpl
      .replace(/\{nombre\}/gi, values.nombre)
      .replace(/\{escala\}/gi, String(values.escala))
      .replace(/\{modelo\}/gi, values.modelo)
      .replace(INVALID_FILENAME_CHARS, "_")
      .replace(/\s+/g, " ")
      .replace(/^[\s.]+|[\s.]+$/g, "");

  const result = render(template);
  return result || render(fallbackTemplate) || "imagen-prisma-upscaler";
}

/** Un nombre sin ningún marcador de escala podría sobrescribir resultados previos. */
export function templateNeedsScaleHint(template: string): boolean {
  return !/\{escala\}/i.test(template) || !/\{nombre\}/i.test(template);
}
