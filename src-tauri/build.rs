fn main() {
    // MISTER_PLIS_CHANNEL / MISTER_PLIS_BRANCH set when building are built into the app (src/code.rs)
    println!("cargo:rerun-if-env-changed=MISTER_PLIS_BRANCH");
    println!("cargo:rerun-if-env-changed=MISTER_PLIS_CHANNEL");
    if let Ok(c) = std::env::var("MISTER_PLIS_CHANNEL") {
        let c = c.trim();
        if !c.is_empty() && c != "stable" && c != "beta" {
            panic!("MISTER_PLIS_CHANNEL should be stable or beta, not {c:?}");
        }
    }
    tauri_build::build()
}
