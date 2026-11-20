//! Temas y tokens semánticos de Prisma Upscaler.
use gpui_kit::{Background, BoxShadow, Hsla, Pixels, linear_color_stop, linear_gradient, px, rgb};

pub fn hex(valor: u32) -> Hsla {
    Hsla::from(rgb(valor))
}
pub fn hexa(valor: u32, alfa: f32) -> Hsla {
    let mut color = hex(valor);
    color.a = alfa;
    color
}
pub fn degradado(desde: u32, hasta: u32, alfa: f32) -> Background {
    linear_gradient(
        135.0,
        linear_color_stop(hexa(desde, alfa), 0.0),
        linear_color_stop(hexa(hasta, alfa), 1.0),
    )
}
/// Compone una capa de color sobre su fondo para que el halo no tiña el interior.
pub fn tinte(fondo: u32, color: u32, alfa: f32) -> Hsla {
    hex(fondo).blend(hexa(color, alfa))
}

#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub bg_base: u32,
    pub bg_surface: u32,
    pub bg_surface_elevated: u32,
    pub bg_surface_hover: u32,
    pub bg_surface_active: u32,
    pub bg_modal: u32,
    pub bg_overlay: u32,
    pub bg_viewer: u32,
    pub primary: u32,
    pub primary_hover: u32,
    pub primary_pressed: u32,
    pub primary_end: u32,
    pub primary_end_hover: u32,
    pub primary_end_pressed: u32,
    pub accent_cyan: u32,
    pub accent_purple: u32,
    pub accent_pink: u32,
    pub accent_emerald: u32,
    pub accent_amber: u32,
    pub accent_rose: u32,
    pub info: u32,
    pub text_main: u32,
    pub text_muted: u32,
    pub text_dim: u32,
    pub on_accent: u32,
    pub on_overlay: u32,
    pub border_color: u32,
    pub border_alpha: f32,
    pub shadow: u32,
    pub dark: bool,
    pub efectos: bool,
}

#[derive(Clone, Copy)]
pub struct Tema {
    pub id: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    pub tokens: Tokens,
}

pub const CLASICO: Tema = Tema {
    id: "prisma-clasico",
    nombre: "Prisma Clásico",
    descripcion: "La paleta original de Prisma Upscaler, con fondos azul oscuro y acentos índigo.",
    tokens: Tokens {
        bg_base: 0x0b0f19,
        bg_surface: 0x111726,
        bg_surface_elevated: 0x182238,
        bg_surface_hover: 0x1f2c48,
        bg_surface_active: 0x273658,
        bg_modal: 0x101524,
        bg_overlay: 0x0f172a,
        bg_viewer: 0x06080d,
        primary: 0x6366f1,
        primary_hover: 0x4f46e5,
        primary_pressed: 0x4338ca,
        primary_end: 0x8b5cf6,
        primary_end_hover: 0x7c3aed,
        primary_end_pressed: 0x6d28d9,
        accent_cyan: 0x06b6d4,
        accent_purple: 0xa855f7,
        accent_pink: 0xec4899,
        accent_emerald: 0x10b981,
        accent_amber: 0xf59e0b,
        accent_rose: 0xf43f5e,
        info: 0x38bdf8,
        text_main: 0xf8fafc,
        text_muted: 0x94a3b8,
        text_dim: 0x64748b,
        on_accent: 0xffffff,
        on_overlay: 0xffffff,
        border_color: 0xffffff,
        border_alpha: 0.08,
        shadow: 0x000000,
        dark: true,
        efectos: true,
    },
};
pub const AURORA_OSCURO: Tema = Tema {
    id: "aurora-oscuro",
    nombre: "Aurora Oscuro",
    descripcion: "Tema compartido Biglex en modo oscuro con matiz verde profundo y acento Ely turquesa.",
    tokens: Tokens {
        bg_base: 0x020908,
        bg_surface: 0x071512,
        bg_surface_elevated: 0x0b1d18,
        bg_surface_hover: 0x10211c,
        bg_surface_active: 0x091713,
        bg_modal: 0x0b1d18,
        bg_overlay: 0x020908,
        bg_viewer: 0x020706,
        primary: 0x00c9b9,
        primary_hover: 0x40dfd1,
        primary_pressed: 0x00ab9d,
        primary_end: 0x00ab9d,
        primary_end_hover: 0x40dfd1,
        primary_end_pressed: 0x008f83,
        accent_cyan: 0x00c9b9,
        accent_purple: 0xa855f7,
        accent_pink: 0xec4899,
        accent_emerald: 0x10b981,
        accent_amber: 0xf59e0b,
        accent_rose: 0xf43f5e,
        info: 0x00c9b9,
        text_main: 0xffffff,
        text_muted: 0xc3dad3,
        text_dim: 0x93aaa3,
        on_accent: 0x000000,
        on_overlay: 0xffffff,
        border_color: 0x28453e,
        border_alpha: 0.90,
        shadow: 0x000000,
        dark: true,
        efectos: true,
    },
};

pub const AURORA_CLARO: Tema = Tema {
    id: "aurora-claro",
    nombre: "Aurora Claro",
    descripcion: "Tema compartido Biglex en modo claro con superficies menta y acento Ely turquesa.",
    tokens: Tokens {
        bg_base: 0xfafffd,
        bg_surface: 0xf6fbf9,
        bg_surface_elevated: 0xeaf6f1,
        bg_surface_hover: 0xfbfefc,
        bg_surface_active: 0xdeeee7,
        bg_modal: 0xeaf6f1,
        bg_overlay: 0x071512,
        bg_viewer: 0xe2ebe7,
        primary: 0x00c9b9,
        primary_hover: 0x40dfd1,
        primary_pressed: 0x00ab9d,
        primary_end: 0x00ab9d,
        primary_end_hover: 0x40dfd1,
        primary_end_pressed: 0x008f83,
        accent_cyan: 0x00695f,
        accent_purple: 0x7c3aed,
        accent_pink: 0xdb2777,
        accent_emerald: 0x059669,
        accent_amber: 0xd97706,
        accent_rose: 0xe11d48,
        info: 0x00695f,
        text_main: 0x000000,
        text_muted: 0x28453e,
        text_dim: 0x51665e,
        on_accent: 0x000000,
        on_overlay: 0xffffff,
        border_color: 0xc3dad3,
        border_alpha: 1.0,
        shadow: 0x000000,
        dark: false,
        efectos: true,
    },
};

pub const CLASICO_CLARO: Tema = Tema {
    id: "prisma-clasico-claro",
    nombre: "Prisma Clásico Claro",
    descripcion: "Variante clara de la paleta original de Prisma Upscaler con acentos índigo.",
    tokens: Tokens {
        bg_base: 0xf8faff,
        bg_surface: 0xf1f5fe,
        bg_surface_elevated: 0xe5ecfc,
        bg_surface_hover: 0xeef3fe,
        bg_surface_active: 0xdce6fa,
        bg_modal: 0xf1f5fe,
        bg_overlay: 0x0f172a,
        bg_viewer: 0xe2e8f0,
        primary: 0x4f46e5,
        primary_hover: 0x4338ca,
        primary_pressed: 0x3730a3,
        primary_end: 0x7c3aed,
        primary_end_hover: 0x6d28d9,
        primary_end_pressed: 0x5b21b6,
        accent_cyan: 0x0891b2,
        accent_purple: 0x7c3aed,
        accent_pink: 0xdb2777,
        accent_emerald: 0x059669,
        accent_amber: 0xd97706,
        accent_rose: 0xe11d48,
        info: 0x0284c7,
        text_main: 0x0f172a,
        text_muted: 0x475569,
        text_dim: 0x64748b,
        on_accent: 0xffffff,
        on_overlay: 0xffffff,
        border_color: 0xcbd5e1,
        border_alpha: 1.0,
        shadow: 0x0f172a,
        dark: false,
        efectos: true,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ModoColor {
    #[default]
    Automatico,
    Claro,
    Oscuro,
}

#[derive(Clone, Copy)]
pub struct FamiliaTema {
    pub id: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    pub oscuro: &'static Tema,
    pub claro: &'static Tema,
}

pub const FAMILIAS: &[FamiliaTema] = &[
    FamiliaTema {
        id: "aurora",
        nombre: "Aurora",
        descripcion: "Tema compartido Biglex con superficies verde/menta y acento Ely turquesa.",
        oscuro: &AURORA_OSCURO,
        claro: &AURORA_CLARO,
    },
    FamiliaTema {
        id: "prisma-clasico",
        nombre: "Prisma Clásico",
        descripcion: "Paleta original de Prisma Upscaler con tonos azul/pizarra y acento índigo.",
        oscuro: &CLASICO,
        claro: &CLASICO_CLARO,
    },
];

pub fn normalizar_familia(id: &str) -> &'static str {
    match id {
        "aurora" | "aurora-oscuro" | "aurora-claro" => "aurora",
        "prisma-clasico" | "prisma-clasico-claro" => "prisma-clasico",
        _ => "aurora",
    }
}

pub fn familia_valida(id: &str) -> bool {
    matches!(
        id,
        "aurora" | "aurora-oscuro" | "aurora-claro" | "prisma-clasico" | "prisma-clasico-claro"
    )
}

#[cfg(target_os = "windows")]
pub fn sistema_oscuro() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut dato: u32 = 0;
    let mut tamano: u32 = std::mem::size_of::<u32>() as u32;
    let estado = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut dato as *mut u32 as *mut std::ffi::c_void),
            Some(&mut tamano),
        )
    };
    if estado.is_ok() {
        dato == 0
    } else {
        true
    }
}

#[cfg(not(target_os = "windows"))]
pub fn sistema_oscuro() -> bool {
    true
}

pub fn resolver(id: &str, modo: ModoColor) -> &'static Tema {
    let oscuro = match modo {
        ModoColor::Automatico => sistema_oscuro(),
        ModoColor::Claro => false,
        ModoColor::Oscuro => true,
    };
    let familia = match normalizar_familia(id) {
        "prisma-clasico" => &FAMILIAS[1],
        _ => &FAMILIAS[0],
    };
    if oscuro {
        familia.oscuro
    } else {
        familia.claro
    }
}

/// Las nuevas paletas se añaden aquí; las vistas no contienen sus colores.
pub const TEMAS: &[Tema] = &[AURORA_OSCURO, AURORA_CLARO, CLASICO, CLASICO_CLARO];
pub fn buscar(id: &str) -> Option<&'static Tema> {
    TEMAS.iter().find(|tema| tema.id == id)
}

impl Tokens {
    pub fn borde(self) -> Hsla {
        hexa(self.border_color, self.border_alpha)
    }
    fn sombra(self, color: u32, alfa: f32, y: f32, radio: f32) -> Vec<BoxShadow> {
        if !self.efectos {
            return vec![];
        }
        vec![BoxShadow::new(px(0.0), px(y), hexa(color, alfa)).blur_radius(px(radio))]
    }
    pub fn sombra_control(self) -> Vec<BoxShadow> {
        self.sombra(self.shadow, 0.15, 2.0, 6.0)
    }
    pub fn sombra_suave(self) -> Vec<BoxShadow> {
        self.sombra(self.shadow, 0.30, 2.0, 8.0)
    }
    pub fn sombra_elevada(self) -> Vec<BoxShadow> {
        self.sombra(self.shadow, 0.40, 8.0, 24.0)
    }
    pub fn resplandor(self, color: u32, alfa: f32, radio: f32) -> Vec<BoxShadow> {
        self.sombra(color, alfa, 0.0, radio)
    }
    pub fn sombra_accion(self, resaltada: bool) -> Vec<BoxShadow> {
        if resaltada {
            self.sombra(self.primary, 0.40, 6.0, 22.0)
        } else {
            self.sombra(self.primary, 0.30, 4.0, 16.0)
        }
    }
    pub fn sombra_modal(self) -> Vec<BoxShadow> {
        let mut sombras = self.sombra(self.shadow, 0.65, 24.0, 60.0);
        sombras.extend(self.resplandor(self.primary, 0.10, 40.0));
        sombras
    }
}

pub fn aplicar(paleta: Tokens, cx: &mut gpui_kit::App) {
    {
        use gpui_kit::base::{Theme as TemaBase, ThemeAppearance};
        let tema = TemaBase::global_mut(cx);
        tema.appearance = if paleta.dark {
            ThemeAppearance::Dark
        } else {
            ThemeAppearance::Light
        };
        let colores = &mut tema.tokens.colors;
        colores.background = hex(paleta.bg_base);
        colores.foreground = hex(paleta.text_main);
        colores.surface = hex(paleta.bg_surface);
        colores.surface_foreground = hex(paleta.text_main);
        colores.primary = hex(paleta.primary);
        colores.primary_foreground = hex(paleta.on_accent);
        colores.secondary = hex(paleta.bg_surface_elevated);
        colores.secondary_foreground = hex(paleta.text_main);
        colores.muted = hex(paleta.bg_surface_elevated);
        colores.muted_foreground = hex(paleta.text_muted);
        colores.accent = hex(paleta.accent_cyan);
        colores.accent_foreground = hex(paleta.on_accent);
        colores.destructive = hex(paleta.accent_rose);
        colores.destructive_foreground = hex(paleta.on_accent);
        colores.border = paleta.borde();
        // Los campos de texto se apoyan en la superficie elevada para
        // separarse de las tarjetas que los contienen.
        colores.input = hex(paleta.bg_surface_elevated);
        colores.ring = hexa(paleta.primary, 0.5);
        let radios = &mut tema.tokens.radius;
        radios.sm = px(RADIUS_SM);
        radios.md = px(RADIUS_MD);
        radios.lg = px(RADIUS_LG);
        radios.xl = px(RADIUS_XL);
        radios.full = px(9999.0);
        let espaciado = &mut tema.tokens.spacing;
        espaciado.xxs = px(2.0);
        espaciado.xs = px(4.0);
        espaciado.sm = px(8.0);
        espaciado.md = px(12.0);
        espaciado.lg = px(16.0);
        espaciado.xl = px(24.0);
        espaciado.xxl = px(32.0);
    }
    {
        use gpui_kit::component::{Theme as TemaComponente, ThemeMode};
        let tokens = gpui_kit::base::Theme::global(cx).tokens;
        let tema = TemaComponente::global_mut(cx);
        tema.mode = if paleta.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        tema.apply_semantic_tokens(&tokens);
        tema.font_size = px(14.0);
    }
}
pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 16.0;
pub const RADIUS_XL: f32 = 24.0;
pub const ALTO_CABECERA: f32 = 56.0;
pub const ANCHO_BARRA: f32 = 295.0;
pub const RELLENO: f32 = 18.0;
pub fn radio(valor: f32) -> Pixels {
    px(valor)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registro_estable_y_efectos_opcionales() {
        assert!(buscar("prisma-clasico").is_some());
        assert!(buscar("tema-inexistente").is_none());
        let mut tokens = CLASICO.tokens;
        tokens.efectos = false;
        assert!(tokens.sombra_modal().is_empty());
        assert!(tokens.sombra_accion(true).is_empty());
        assert!(tokens.resplandor(tokens.primary, 0.15, 36.0).is_empty());
        assert_eq!(tinte(tokens.bg_base, tokens.primary, 0.04).a, 1.0);
    }
}
