// Добавляет в exe значок и сведения о версии.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let version = env!("CARGO_PKG_VERSION");
    // Подстановка в текст надёжнее макросов: rc.exe и windres
    // по-разному обрабатывают кавычки в параметрах.
    let icon = root
        .join("assets/icon.ico")
        .display()
        .to_string()
        .replace('\\', "/");
    let script = std::fs::read_to_string(root.join("assets/app.rc"))
        .expect("нет файла assets/app.rc")
        .replace("@ICON@", &icon)
        .replace(
            "@VERSION_COMMAS@",
            &format!("{},0", version.replace('.', ",")),
        )
        .replace("@VERSION@", version);
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("app.rc");
    std::fs::write(&out, script).expect("не удалось записать app.rc");
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_optional()
        .expect("не удалось добавить ресурсы Windows");
}
