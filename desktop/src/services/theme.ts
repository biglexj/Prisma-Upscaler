export type ThemeFamily = "aurora" | "classic";
export type ColorMode = "system" | "light" | "dark";
export type ResolvedThemeId =
  | "aurora-dark"
  | "aurora-light"
  | "classic-dark"
  | "classic-light";

export interface ThemePreference {
  family: ThemeFamily;
  mode: ColorMode;
}

export interface ThemeFamilyOption {
  id: ThemeFamily;
  name: string;
  description: string;
  swatchesDark: [string, string, string, string];
  swatchesLight: [string, string, string, string];
}

export interface ColorModeOption {
  id: ColorMode;
  label: string;
  description: string;
}

export const THEME_FAMILIES: ThemeFamilyOption[] = [
  {
    id: "aurora",
    name: "Aurora",
    description:
      "Tema compartido Biglex con superficies verde/menta y acento Ely turquesa.",
    swatchesDark: ["#020908", "#071512", "#0B1D18", "#00C9B9"],
    swatchesLight: ["#FAFFFD", "#F6FBF9", "#EAF6F1", "#00C9B9"],
  },
  {
    id: "classic",
    name: "Prisma Clásico",
    description:
      "Paleta original de Prisma Upscaler con tonos azul/pizarra y acento índigo.",
    swatchesDark: ["#0b0f19", "#111726", "#182238", "#6366f1"],
    swatchesLight: ["#f8faff", "#f1f5fe", "#e5ecfc", "#4f46e5"],
  },
];

export const COLOR_MODES: ColorModeOption[] = [
  {
    id: "system",
    label: "Automático",
    description: "Sigue la apariencia del sistema",
  },
  {
    id: "light",
    label: "Claro",
    description: "Superficies luminosas",
  },
  {
    id: "dark",
    label: "Oscuro",
    description: "Superficies oscuras",
  },
];

const STORAGE_KEY = "prisma_upscaler_theme_pref";
const LEGACY_STORAGE_KEY = "prisma_upscaler_theme";

export function isSystemDark(): boolean {
  try {
    return window.matchMedia("(prefers-color-scheme: dark)").matches;
  } catch {
    return true;
  }
}

export function resolveEffectiveTheme(
  family: ThemeFamily,
  mode: ColorMode
): ResolvedThemeId {
  const isDark = mode === "dark" || (mode === "system" && isSystemDark());
  if (family === "aurora") {
    return isDark ? "aurora-dark" : "aurora-light";
  }
  return isDark ? "classic-dark" : "classic-light";
}

export function getSavedThemePreference(): ThemePreference {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as Partial<ThemePreference>;
      const family: ThemeFamily =
        parsed.family === "classic" ? "classic" : "aurora";
      const mode: ColorMode =
        parsed.mode === "light" || parsed.mode === "dark" || parsed.mode === "system"
          ? parsed.mode
          : "system";
      return { family, mode };
    }

    const legacy = localStorage.getItem(LEGACY_STORAGE_KEY);
    if (legacy === "aurora-light") return { family: "aurora", mode: "light" };
    if (legacy === "aurora-dark") return { family: "aurora", mode: "dark" };
    if (legacy === "classic") return { family: "classic", mode: "dark" };
  } catch {
    // Ignore storage access failures.
  }
  return { family: "aurora", mode: "system" };
}

export function applyThemePreference(pref: ThemePreference): ResolvedThemeId {
  const resolved = resolveEffectiveTheme(pref.family, pref.mode);
  document.documentElement.dataset.theme = resolved;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(pref));
  } catch {
    // Ignore storage access failures.
  }
  return resolved;
}

export function subscribeSystemTheme(onChange: () => void): () => void {
  try {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  } catch {
    return () => {};
  }
}
