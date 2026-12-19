fn main() {
    println!("cargo:rerun-if-env-changed=LEONIDA_UPDATER_PUBLIC_KEY");
    tauri_build::build()
}
