include!("../../../crates/build_version_support.rs");

fn main() {
    emit_build_version();
    tauri_build::build()
}
