//! Integra el icono oficial de Windows y extrae del `Cargo.lock` las versiones
//! reales de la pila GPUI para mostrarlas en la ventana de prueba.
//!
//! GPUI no expone una constante de versión, de modo que la fuente de verdad
//! es el lockfile resuelto: si `gpui-kit` actualiza su `gpui-pre`, la ventana
//! muestra la versión que realmente se compiló.

use std::collections::HashMap;
use std::fs;

/// Paquete del registro -> variable de entorno expuesta al binario.
/// `gpui-pre` es el paquete que publica la biblioteca `gpui`.
const PAQUETES: &[(&str, &str)] = &[
    ("gpui-pre", "GPUI_VERSION"),
    ("gpui-kit", "GPUI_KIT_VERSION"),
];

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=../assets/branding/icons/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_required()
            .expect("no se pudo integrar el icono oficial de Prisma Upscaler");
    }

    let lock = fs::read_to_string("Cargo.lock").unwrap_or_default();
    let versiones = leer_versiones(&lock);

    for (paquete, variable) in PAQUETES {
        let version = versiones
            .get(*paquete)
            .cloned()
            .unwrap_or_else(|| "desconocida".into());
        println!("cargo:rustc-env={}={}", variable, version);
    }
}

/// Lee los campos `name` y `version` de los bloques `[[package]]` del lockfile.
fn leer_versiones(lock: &str) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    let mut nombre: Option<String> = None;

    for linea in lock.lines() {
        let linea = linea.trim();
        if let Some(resto) = linea.strip_prefix("name = \"") {
            nombre = resto.strip_suffix('"').map(|s| s.to_string());
        } else if let Some(resto) = linea.strip_prefix("version = \"") {
            if let (Some(n), Some(v)) = (nombre.as_ref(), resto.strip_suffix('"')) {
                mapa.insert(n.clone(), v.to_string());
            }
        }
    }

    mapa
}
