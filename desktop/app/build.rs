//! Gathers the interface: the extension's own files, plus the few the app adds or replaces.
use std::{fs, path::Path};

fn copy(from: &Path, to: &Path) {
    println!("cargo:rerun-if-changed={}", from.display());
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for f in fs::read_dir(from).unwrap().flatten() {
            copy(&f.path(), &to.join(f.file_name()));
        }
    } else {
        fs::copy(from, to).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    }
}

fn main() {
    let (root, web) = (Path::new("../.."), Path::new("web"));
    let _ = fs::remove_dir_all(web);
    for d in ["ui", "lib", "_locales"] {
        copy(&root.join(d), &web.join(d));
    }
    copy(Path::new("ui"), &web.join("ui"));
    // App and extension carry the same number, and show it.
    let (version, manifest) = (std::env::var("CARGO_PKG_VERSION").unwrap(), fs::read_to_string(root.join("manifest.json")).unwrap());
    println!("cargo:rerun-if-changed=../../manifest.json");
    assert!(manifest.contains(&format!("\"version\": \"{version}\"")), "manifest.json and desktop/Cargo.toml must have the same version");
    let shim = web.join("ui/shim.js");
    let s = fs::read_to_string(&shim).unwrap();
    assert!(s.contains("'VERSION'"), "shim.js changed shape");
    fs::write(&shim, s.replacen("'VERSION'", &format!("'{version}'"), 1)).unwrap();
    for page in ["popup", "vu", "test"] {
        let f = web.join("ui").join(format!("{page}.html"));
        let s = fs::read_to_string(&f).unwrap();
        // The stand-in for the browser comes first, the app's texts right after the extension's.
        let s = s.replacen("<script src=\"../lib/defaults.js\">", "<script src=\"shim.js\"></script>\n<script src=\"strings.js\"></script>\n<script src=\"../lib/defaults.js\">", 1);
        let s = s.replace("<script src=\"../lib/hrir.js\"></script>\n", "").replace("<script src=\"../lib/engine.js\"></script>\n", "");
        let s = s.replace("<script src=\"i18n.js\"></script>", "<script src=\"i18n.js\"></script>\n<script src=\"after.js\"></script>");
        let s = if s.contains("rules.js") { s } else { s.replace("<script src=\"../lib/defaults.js\"></script>", "<script src=\"../lib/defaults.js\"></script>\n<script src=\"../lib/rules.js\"></script>\n<script src=\"../lib/sound.js\"></script>") };
        assert!(s.contains("shim.js") && s.contains("after.js"), "{page}.html changed shape");
        fs::write(f, s.replace("popup.css\">", "popup.css\">\n<link rel=\"stylesheet\" href=\"app.css\">")).unwrap();
    }
    tauri_build::build();
}
