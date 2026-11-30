fn main() {
    // The window/taskbar icon is baked in at compile time. Rebuild when it changes,
    // so `tauri dev` picks up a new icon without a manual `cargo clean`.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
