//! Tokens visuales de Prisma Upscaler.
//!
//! Portado literal del tema oscuro de la GUI actual (`desktop/src/index.css`
//! y `desktop/src/app/App.css`), de modo que la interfaz GPUI conserve la
//! identidad del producto.

use gpui_kit::{Hsla, Pixels, px, rgb};

/// Convierte un color hexadecimal (0xRRGGBB) al tipo de color de GPUI.
pub fn hex(valor: u32) -> Hsla {
    Hsla::from(rgb(valor))
}

/// Igual que [`hex`], pero con alfa explícito.
pub fn hexa(valor: u32, alfa: f32) -> Hsla {
    let mut color = hex(valor);
    color.a = alfa;
    color
}

// --- Fondos -----------------------------------------------------------------
pub const BG_BASE: u32 = 0x0b0f19;
pub const BG_SURFACE: u32 = 0x111726;
pub const BG_SURFACE_ELEVATED: u32 = 0x182238;
pub const BG_SURFACE_HOVER: u32 = 0x1f2c48;
pub const BG_SURFACE_ACTIVE: u32 = 0x273658;

// --- Marca y acentos --------------------------------------------------------
pub const PRIMARY: u32 = 0x6366f1;
pub const PRIMARY_HOVER: u32 = 0x4f46e5;
pub const ACCENT_CYAN: u32 = 0x06b6d4;
pub const ACCENT_PURPLE: u32 = 0xa855f7;
pub const ACCENT_PINK: u32 = 0xec4899;
pub const ACCENT_EMERALD: u32 = 0x10b981;
pub const ACCENT_AMBER: u32 = 0xf59e0b;
pub const ACCENT_ROSE: u32 = 0xf43f5e;

// --- Texto ------------------------------------------------------------------
pub const TEXT_MAIN: u32 = 0xf8fafc;
pub const TEXT_MUTED: u32 = 0x94a3b8;
pub const TEXT_DIM: u32 = 0x64748b;

// --- Radios (px) ------------------------------------------------------------
pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 16.0;
pub const RADIUS_XL: f32 = 24.0;

/// Borde sutil de la interfaz: `rgba(255, 255, 255, 0.08)`.
pub fn borde() -> Hsla {
    hexa(0xffffff, 0.08)
}

/// Halo del color principal: `rgba(99, 102, 241, 0.35)`.
pub fn halo_principal() -> Hsla {
    hexa(PRIMARY, 0.35)
}

/// Aplica el tema oscuro de Prisma Upscaler a la aplicación.
pub fn aplicar(cx: &mut gpui_kit::App) {
    // Capa base (gpui-base): tokens semánticos que la capa de componentes
    // consume a través de `sync_base`.
    {
        use gpui_kit::base::{Theme as TemaBase, ThemeAppearance};

        let tema = TemaBase::global_mut(cx);
        tema.appearance = ThemeAppearance::Dark;

        let colores = &mut tema.tokens.colors;
        colores.background = hex(BG_BASE);
        colores.foreground = hex(TEXT_MAIN);
        colores.surface = hex(BG_SURFACE);
        colores.surface_foreground = hex(TEXT_MAIN);
        colores.primary = hex(PRIMARY);
        colores.primary_foreground = hex(0xffffff);
        colores.secondary = hex(BG_SURFACE_ELEVATED);
        colores.secondary_foreground = hex(TEXT_MAIN);
        colores.muted = hex(BG_SURFACE_ELEVATED);
        colores.muted_foreground = hex(TEXT_MUTED);
        colores.accent = hex(ACCENT_CYAN);
        colores.accent_foreground = hex(0xffffff);
        colores.destructive = hex(ACCENT_ROSE);
        colores.destructive_foreground = hex(0xffffff);
        colores.border = borde();
        colores.input = hex(BG_SURFACE);
        colores.ring = hexa(PRIMARY, 0.5);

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

    // Capa de componentes (gpui-component): hereda los tokens semánticos.
    {
        use gpui_kit::component::{Theme as TemaComponente, ThemeMode};

        let tokens = gpui_kit::base::Theme::global(cx).tokens;
        let tema = TemaComponente::global_mut(cx);
        tema.mode = ThemeMode::Dark;
        tema.apply_semantic_tokens(&tokens);
        tema.font_size = px(14.0);
    }
}

/// Alto de la cabecera, en px.
pub const ALTO_CABECERA: f32 = 56.0;

/// Ancho del panel lateral, en px.
pub const ANCHO_BARRA: f32 = 295.0;

/// Relleno del área principal, en px.
pub const RELLENO: f32 = 18.0;

/// Devuelve el ancho en píxeles de un valor de tema de radio.
pub fn radio(valor: f32) -> Pixels {
    px(valor)
}
