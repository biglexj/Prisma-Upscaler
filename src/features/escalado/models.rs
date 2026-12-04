//! Catálogo de motores y modelos.
//!
//! Portado de `desktop/src/services/api.ts` (constantes `DEFAULT_MODELS` y
//! `OPTIONAL_COMMUNITY_MODELS`) para que la interfaz GPUI muestre exactamente
//! los mismos motores, descripciones y escalas.

use crate::theme::Tokens;
use prisma_upscaler_processing::Engine;
use std::borrow::Cow;

/// Categoría visual de un modelo, con su color de etiqueta.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Categoria {
    Anime,
    Fotografia,
    Nitidez,
    Restauracion,
    Compacto,
    General,
}

impl Categoria {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Categoria::Anime => "Anime y Dibujos 2D",
            Categoria::Fotografia => "Fotografía y Realismo",
            Categoria::Nitidez => "Nitidez Extrema",
            Categoria::Restauracion => "Restauración Fiel",
            Categoria::Compacto => "Video / Ultrarrápido",
            Categoria::General => "Propósito General",
        }
    }

    pub fn color(self, paleta: Tokens) -> u32 {
        match self {
            Categoria::Anime => paleta.accent_pink,
            Categoria::Fotografia => paleta.info,
            Categoria::Nitidez => paleta.accent_amber,
            Categoria::Restauracion => paleta.accent_emerald,
            Categoria::Compacto => paleta.accent_cyan,
            Categoria::General => paleta.accent_purple,
        }
    }

    /// Icono de la categoría en el catálogo de modelos.
    pub fn icono(self) -> gpui_kit::assets::IconName {
        use gpui_kit::assets::IconName;
        match self {
            Categoria::Anime => IconName::Palette,
            Categoria::Fotografia => IconName::Camera,
            Categoria::Nitidez => IconName::Flame,
            Categoria::Restauracion => IconName::SlidersHorizontal,
            Categoria::Compacto => IconName::Zap,
            Categoria::General => IconName::Layers,
        }
    }
}

/// Un motor o modelo disponible.
#[derive(Clone, Debug)]
pub struct Modelo {
    pub id: Cow<'static, str>,
    pub nombre: Cow<'static, str>,
    pub descripcion: Cow<'static, str>,
    pub escalas: &'static [u32],
    pub categoria: Categoria,
    pub arquitectura: Cow<'static, str>,
    /// Vista previa de la comparativa (imagen de referencia del original).
    pub previa: Option<&'static str>,
    /// Motor de `processing` asociado; `None` significa motor NCNN con modelo.
    pub motor: Option<Engine>,
}

impl Modelo {
    /// `true` si el motor es un modelo de IA (NCNN) y no un escalador por shader.
    pub fn es_neural(&self) -> bool {
        self.motor.is_none()
    }
}

/// Los siete modelos base de la aplicación.
pub const MODELOS_BASE: &[Modelo] = &[
    Modelo {
        id: Cow::Borrowed("nis"),
        nombre: Cow::Borrowed("NVIDIA Image Scaling"),
        descripcion: Cow::Borrowed(
            "Escalado espacial y enfoque. Compatible con NVIDIA, AMD e Intel; no utiliza IA.",
        ),
        escalas: &[1, 2, 3, 4],
        categoria: Categoria::General,
        arquitectura: Cow::Borrowed("NIS · GPU"),
        previa: None,
        motor: Some(Engine::Nis),
    },
    Modelo {
        id: Cow::Borrowed("fsr1"),
        nombre: Cow::Borrowed("AMD FidelityFX FSR 1"),
        descripcion: Cow::Borrowed(
            "Escalado de bordes EASU y enfoque RCAS de AMD. Compatible con NVIDIA, AMD e Intel; no utiliza IA.",
        ),
        escalas: &[1, 2, 3, 4],
        categoria: Categoria::General,
        arquitectura: Cow::Borrowed("FSR 1 · GPU"),
        previa: None,
        motor: Some(Engine::Fsr1),
    },
    Modelo {
        id: Cow::Borrowed("realesrgan-x4plus-anime"),
        nombre: Cow::Borrowed("RealESRGAN Anime 4x (Arte Digital)"),
        descripcion: Cow::Borrowed(
            "Modelo insignia para ilustraciones digitales, anime, dibujos 2D y líneas nítidas sin artefactos de compresión.",
        ),
        escalas: &[2, 3, 4],
        categoria: Categoria::Anime,
        arquitectura: Cow::Borrowed("RRDBNet"),
        previa: Some("realesrgan-x4plus-anime.webp"),
        motor: None,
    },
    Modelo {
        id: Cow::Borrowed("realesrgan-x4plus"),
        nombre: Cow::Borrowed("RealESRGAN Photo 4x (Fotografía Real)"),
        descripcion: Cow::Borrowed(
            "Modelo insignia para fotos del mundo real con reducción de ruido digital y retención de color.",
        ),
        escalas: &[2, 3, 4],
        categoria: Categoria::Fotografia,
        arquitectura: Cow::Borrowed("RRDBNet"),
        previa: Some("realesrgan-x4plus.webp"),
        motor: None,
    },
    Modelo {
        id: Cow::Borrowed("ultrasharp"),
        nombre: Cow::Borrowed("UltraSharp 4x"),
        descripcion: Cow::Borrowed(
            "Acentuación agresiva de nitidez y micro-detalles en bordes de alta frecuencia y texturas.",
        ),
        escalas: &[2, 3, 4],
        categoria: Categoria::Nitidez,
        arquitectura: Cow::Borrowed("RRDBNet"),
        previa: Some("ultrasharp.webp"),
        motor: None,
    },
    Modelo {
        id: Cow::Borrowed("remacri"),
        nombre: Cow::Borrowed("Remacri 4x"),
        descripcion: Cow::Borrowed(
            "Restaura texturas y grano con ultra-alta fidelidad en imágenes comprimidas o degradadas.",
        ),
        escalas: &[2, 3, 4],
        categoria: Categoria::Restauracion,
        arquitectura: Cow::Borrowed("RRDBNet"),
        previa: Some("remacri.webp"),
        motor: None,
    },
    Modelo {
        id: Cow::Borrowed("ultramix_balanced"),
        nombre: Cow::Borrowed("UltraMix Balanced 4x"),
        descripcion: Cow::Borrowed(
            "Equilibrio suave entre eliminación de ruido y retención de detalles finos sin sobre-enfocar.",
        ),
        escalas: &[2, 3, 4],
        categoria: Categoria::Fotografia,
        arquitectura: Cow::Borrowed("RRDBNet"),
        previa: Some("ultramix_balanced.webp"),
        motor: None,
    },
];

/// Modelo de la comunidad descargable bajo demanda.
#[derive(Clone, Copy, Debug)]
pub struct ModeloComunidad {
    pub id: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    pub escalas: &'static [u32],
    pub categoria: Categoria,
    pub arquitectura: &'static str,
    pub origen: &'static str,
    pub tamano_mb: f32,
}

/// Catálogo opcional de la comunidad.
pub const MODELOS_COMUNIDAD: &[ModeloComunidad] = &[
    ModeloComunidad {
        id: "siax_anime",
        nombre: "NMKD Siax Anime 4x",
        descripcion: "Red profunda RRDBNet de alta capacidad representacional para trazos nítidos y sin ruido.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Anime,
        arquitectura: "RRDBNet (NCNN)",
        origen: "OpenModelDB",
        tamano_mb: 66.8,
    },
    ModeloComunidad {
        id: "animesharp",
        nombre: "AnimeSharp V4",
        descripcion: "Modelo de alta fidelidad para trazos anime cristalinos y texturas limpias.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Anime,
        arquitectura: "ESRGAN / NCNN Vulkan",
        origen: "Hugging Face",
        tamano_mb: 33.4,
    },
    ModeloComunidad {
        id: "realesr-animevideov3-x4",
        nombre: "RealESR AnimeVideo v3",
        descripcion: "Arquitectura compacta SRVGGNet de 1.25 MB optimizada para alta velocidad de frames y animación.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Compacto,
        arquitectura: "SRVGGNet",
        origen: "Real-ESRGAN GitHub",
        tamano_mb: 1.25,
    },
];

/// Busca un modelo base por su identificador.
pub fn modelo_base(id: &str) -> Option<&'static Modelo> {
    MODELOS_BASE.iter().find(|m| m.id.eq_ignore_ascii_case(id))
}

/// Devuelve el modelo seleccionado, con la escala ajustada a las soportadas.
pub fn modelo_por_defecto() -> Modelo {
    MODELOS_BASE[2].clone()
}

/// Añade al selector los modelos completos presentes en disco.
pub fn catalogo(archivos: &[crate::servicios::ArchivoModelo]) -> Vec<Modelo> {
    let mut modelos = MODELOS_BASE.to_vec();
    for archivo in archivos
        .iter()
        .filter(|m| m.listo && modelo_base(&m.id).is_none())
    {
        let conocido = MODELOS_COMUNIDAD.iter().find(|m| m.id == archivo.id);
        modelos.push(Modelo {
            id: Cow::Owned(archivo.id.clone()),
            nombre: conocido
                .map(|m| Cow::Borrowed(m.nombre))
                .unwrap_or_else(|| Cow::Owned(archivo.id.clone())),
            descripcion: conocido
                .map(|m| Cow::Borrowed(m.descripcion))
                .unwrap_or(Cow::Borrowed("Modelo NCNN importado.")),
            escalas: &[2, 3, 4],
            categoria: conocido.map(|m| m.categoria).unwrap_or(Categoria::General),
            arquitectura: Cow::Borrowed("NCNN Vulkan"),
            previa: None,
            motor: None,
        });
    }
    modelos
}
