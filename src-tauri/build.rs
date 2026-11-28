use std::{env, fs, path::Path};

fn main() {
    // Embed this version's release notes into the binary so both desktop and phone apps can show
    // "what's new" offline right after an update (empty in dev builds that have no notes file yet).
    let ver = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let notes_dir = Path::new("../release-notes");
    let notes_file = notes_dir.join(format!("v{ver}.md"));
    println!("cargo:rerun-if-changed={}", notes_dir.display());
    println!("cargo:rerun-if-changed={}", notes_file.display());
    let text = fs::read_to_string(&notes_file).unwrap_or_default();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("release_notes.txt");
    fs::write(out, text.replace("\r\n", "\n")).expect("write release_notes.txt");
    tauri_build::build()
}
