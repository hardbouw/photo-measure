//! Copies the shared web app (../index.html and ../aboutkit) into web/, which Tauri then builds into
//! the program. The Android build does the same (copyWebApp in android/app/build.gradle).
use std::{fs, io, path::Path};

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            if entry.file_name() != ".DS_Store" {
                copy(&entry.path(), &to.join(entry.file_name()))?;
            }
        }
        Ok(())
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

fn main() {
    let web = Path::new("web");
    let _ = fs::remove_dir_all(web);
    fs::create_dir_all(web).expect("web folder");
    for name in ["index.html", "aboutkit"] {
        let from = Path::new("..").join(name);
        println!("cargo:rerun-if-changed={}", from.display());
        copy(&from, &web.join(name)).expect("copy the web app");
    }
    println!("cargo:rerun-if-changed=desktop.js");
    tauri_build::build()
}
