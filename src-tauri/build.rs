fn main() {
    println!("cargo:rerun-if-env-changed=MISTER_PLIS_BRANCH");
    tauri_build::build()
}
