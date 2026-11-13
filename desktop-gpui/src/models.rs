//! Catálogo de motores y modelos.
//!
//! Portado de `desktop/src/services/api.ts` (constantes `DEFAULT_MODELS` y
//! `OPTIONAL_COMMUNITY_MODELS`) para que la interfaz GPUI muestre exactamente
//! los mismos motores, descripciones y escalas.

use prisma_upscaler_processing::Engine;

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

    pub fn color(self) -> u32 {
        match self {
            Categoria::Anime => 0xec4899,
            Categoria::Fotografia => 0x3b82f6,
            Categoria::Nitidez => 0xf59e0b,
            Categoria::Restauracion => 0x10b981,
            Categoria::Compacto => 0x06b6d4,
            Categoria::General => 0x8b5cf6,
        }
    }
}

/// Un motor o modelo disponible.
#[derive(Clone, Copy, Debug)]
pub struct Modelo {
    pub id: &'static str,
    pub nombre: &'static str,
    pub descripcion: &'static str,
    pub escalas: &'static [u32],
    pub categoria: Categoria,
    pub arquitectura: &'static str,
    /// Vista previa de la comparativa (imagen de referencia del original).
    pub previa: Option<&'static str>,
    /// Motor de `processing` asociado; `None` significa motor NCNN con modelo.
    pub motor: Option<Engine>,
}

impl Modelo {
    /// `true` si el motor es un modelo de IA (NCNN) y no un escalador por shader.
    pub fn es_neural(self) -> bool {
        self.motor.is_none()
    }
}

/// Los siete modelos base de la aplicación.
pub const MODELOS_BASE: &[Modelo] = &[
    Modelo {
        id: "nis",
        nombre: "NVIDIA Image Scaling",
        descripcion: "Escalado espacial y enfoque. Compatible con NVIDIA, AMD e Intel; no utiliza IA.",
        escalas: &[1, 2, 3, 4],
        categoria: Categoria::General,
        arquitectura: "NIS · GPU",
        previa: None,
        motor: Some(Engine::Nis),
    },
    Modelo {
        id: "fsr1",
        nombre: "AMD FidelityFX FSR 1",
        descripcion: "Escalado de bordes EASU y enfoque RCAS de AMD. Compatible con NVIDIA, AMD e Intel; no utiliza IA.",
        escalas: &[1, 2, 3, 4],
        categoria: Categoria::General,
        arquitectura: "FSR 1 · GPU",
        previa: None,
        motor: Some(Engine::Fsr1),
    },
    Modelo {
        id: "realesrgan-x4plus-anime",
        nombre: "RealESRGAN Anime 4x (Arte Digital)",
        descripcion: "Modelo insignia para ilustraciones digitales, anime, dibujos 2D y líneas nítidas sin artefactos de compresión.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Anime,
        arquitectura: "RRDBNet",
        previa: Some("realesrgan-x4plus-anime.webp"),
        motor: None,
    },
    Modelo {
        id: "realesrgan-x4plus",
        nombre: "RealESRGAN Photo 4x (Fotografía Real)",
        descripcion: "Modelo insignia para fotos del mundo real con reducción de ruido digital y retención de color.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Fotografia,
        arquitectura: "RRDBNet",
        previa: Some("realesrgan-x4plus.webp"),
        motor: None,
    },
    Modelo {
        id: "ultrasharp",
        nombre: "UltraSharp 4x",
        descripcion: "Acentuación agresiva de nitidez y micro-detalles en bordes de alta frecuencia y texturas.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Nitidez,
        arquitectura: "RRDBNet",
        previa: Some("ultrasharp.webp"),
        motor: None,
    },
    Modelo {
        id: "remacri",
        nombre: "Remacri 4x",
        descripcion: "Restaura texturas y grano con ultra-alta fidelidad en imágenes comprimidas o degradadas.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Restauracion,
        arquitectura: "RRDBNet",
        previa: Some("remacri.webp"),
        motor: None,
    },
    Modelo {
        id: "ultramix_balanced",
        nombre: "UltraMix Balanced 4x",
        descripcion: "Equilibrio suave entre eliminación de ruido y retención de detalles finos sin sobre-enfocar.",
        escalas: &[2, 3, 4],
        categoria: Categoria::Fotografia,
        arquitectura: "RRDBNet",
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
    MODELOS_BASE.iter().find(|m| m.id == id)
}

/// Devuelve el modelo seleccionado, con la escala ajustada a las soportadas.
pub fn modelo_por_defecto() -> &'static Modelo {
    &MODELOS_BASE[2]
}
