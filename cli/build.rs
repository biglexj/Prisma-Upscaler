#[cfg(windows)]
fn main() {
    println!("cargo:rerun-if-changed=../app.rc");
    println!("cargo:rerun-if-changed=../assets/branding/icons/icon.ico");
    embed_resource::compile("../app.rc", embed_resource::NONE)
        .manifest_required()
        .expect("no se pudo integrar el icono oficial en la CLI");
}

#[cfg(not(windows))]
fn main() {}
