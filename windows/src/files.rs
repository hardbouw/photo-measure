//! File names, paths and links: the parts of the Windows app that need no window.
use std::path::{Path, PathBuf};

const OPEN: [&str; 9] = ["jpg", "jpeg", "jfif", "png", "webp", "bmp", "gif", "avif", "ico"];

fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Can the app open this file as a photo?
pub fn is_photo(path: &Path) -> bool {
    OPEN.contains(&extension(path).as_str())
}

/// Finished pictures are only ever written as JPEG or PNG.
pub fn is_saveable(path: &Path) -> bool {
    path.is_absolute() && matches!(extension(path).as_str(), "jpg" | "jpeg" | "png")
}

/// A name Windows accepts: no reserved characters or device names, no trailing dots or spaces.
pub fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { ' ' } else { c })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']);
    let (stem, ext) = cleaned.rsplit_once('.').unwrap_or((cleaned, ""));
    // Leave room for the folder: Windows paths are normally limited to 260 characters.
    let stem: String = stem.trim_end().chars().take(120).collect();
    let first = stem.split('.').next().unwrap_or("").trim_end().to_uppercase();
    let device = matches!(first.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((first.starts_with("COM") || first.starts_with("LPT"))
            && first.len() == 4
            && first.as_bytes()[3].is_ascii_digit());
    let stem = match (stem.is_empty(), device) {
        (true, _) => "photo".to_string(),
        (_, true) => format!("{stem}_"),
        _ => stem,
    };
    if ext.is_empty() { stem } else { format!("{stem}.{ext}") }
}

/// `dir/name`, or `dir/name (2)`, `(3)`… when that is taken, so nothing is overwritten.
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let name = safe_name(name);
    let first = dir.join(&name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = name.rsplit_once('.').map_or((name.as_str(), String::new()), |(s, e)| (s, format!(".{e}")));
    (2..).map(|n| dir.join(format!("{stem} ({n}){ext}"))).find(|p| !p.exists()).unwrap()
}

/// The path chosen in the save dialog, with an extension the app can write. A name typed without one
/// gets the default, without overwriting a file the dialog never asked about.
pub fn chosen_path(path: PathBuf, png_only: bool) -> PathBuf {
    let ext = extension(&path);
    if ext == "png" || (!png_only && matches!(ext.as_str(), "jpg" | "jpeg")) {
        return path;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    unique_path(path.parent().unwrap_or(Path::new("")), &format!("{name}.{}", if png_only { "png" } else { "jpg" }))
}

/// Writes through a temporary file, so a full disk or a crash can't leave half a picture.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let done = std::fs::write(&part, bytes).and_then(|_| std::fs::rename(&part, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// The photos named on the command line ("Open with", or files dropped on the program's icon).
pub fn photos_in_args<I: IntoIterator<Item = String>>(args: I, cwd: &Path) -> Vec<PathBuf> {
    args.into_iter().skip(1).filter(|a| !a.starts_with("--")).map(|a| cwd.join(a)).filter(|p| p.is_file()).collect()
}

/// Links the page may open outside the app.
pub fn is_link(url: &str) -> bool {
    let u = url.to_ascii_lowercase();
    ["https://", "http://", "mailto:"].iter().any(|s| u.starts_with(s))
}

/// A file for the page: name length (4 bytes, little endian), name, contents.
pub fn pack(path: &Path) -> std::io::Result<Vec<u8>> {
    let bytes = std::fs::read(path)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut out = Vec::with_capacity(4 + name.len() + bytes.len());
    out.extend_from_slice(&(name.len() as u32).to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    out.extend_from_slice(&bytes);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("photo-measure-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_are_safe_on_windows() {
        assert_eq!(safe_name("Kitchen - measured.jpg"), "Kitchen - measured.jpg");
        assert_eq!(safe_name(r#"a/b\c:d*e?"f"<g>|.png"#), "a b c d e  f  g.png");
        assert_eq!(safe_name("..\\..\\x.jpg"), ".. .. x.jpg");
        assert_eq!(safe_name("con.jpg"), "con_.jpg");
        assert_eq!(safe_name("COM1.png"), "COM1_.png");
        assert_eq!(safe_name("comet.png"), "comet.png");
        assert_eq!(safe_name("name. . "), "name");
        assert_eq!(safe_name(".jpg"), "photo.jpg");
        assert_eq!(safe_name(""), "photo");
        assert_eq!(safe_name("Tafel é 📏.jpg"), "Tafel é 📏.jpg");
        assert!(safe_name(&format!("{}.jpg", "x".repeat(400))).len() < 130);
    }

    #[test]
    fn nothing_is_overwritten() {
        let d = temp("unique");
        assert_eq!(unique_path(&d, "a.jpg"), d.join("a.jpg"));
        std::fs::write(d.join("a.jpg"), "1").unwrap();
        assert_eq!(unique_path(&d, "a.jpg"), d.join("a (2).jpg"));
        std::fs::write(d.join("a (2).jpg"), "1").unwrap();
        assert_eq!(unique_path(&d, "a.jpg"), d.join("a (3).jpg"));
        // typed without an extension while a.jpg exists: the dialog never asked about a.jpg
        assert_eq!(chosen_path(d.join("a"), false), d.join("a (3).jpg"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn chosen_extension() {
        let d = temp("chosen");
        assert_eq!(chosen_path(d.join("b.JPG"), false), d.join("b.JPG"));
        assert_eq!(chosen_path(d.join("b.png"), false), d.join("b.png"));
        assert_eq!(chosen_path(d.join("b.jpg"), true), d.join("b.jpg.png")); // a circle needs transparency
        assert_eq!(chosen_path(d.join("table 1.5"), false), d.join("table 1.5.jpg"));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn writes_replace_whole_files() {
        let d = temp("write");
        let p = d.join("x.jpg");
        write_whole(&p, b"first").unwrap();
        write_whole(&p, b"2").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"2");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
        assert!(write_whole(&d.join("no such folder").join("x.jpg"), b"x").is_err());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn command_line() {
        let d = temp("args");
        std::fs::write(d.join("my photo.jpg"), "1").unwrap();
        let args = ["PhotoMeasure.exe", "my photo.jpg", "missing.jpg", "--flag"].map(String::from);
        assert_eq!(photos_in_args(args, &d), [d.join("my photo.jpg")]);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn kinds_and_links() {
        assert!(is_photo(Path::new("a.JPEG")) && !is_photo(Path::new("a.pdf")) && !is_photo(Path::new("jpg")));
        let abs = std::env::temp_dir();
        assert!(is_saveable(&abs.join("a.jpg")) && !is_saveable(&abs.join("a.exe")) && !is_saveable(Path::new("a.jpg")));
        assert!(is_link("https://hbit.co.za") && is_link("MAILTO:a@b.c"));
        assert!(!is_link("file:///c:/windows/system32/calc.exe") && !is_link("calc.exe") && !is_link("javascript:1"));
    }

    #[test]
    fn packed_file() {
        let d = temp("pack");
        std::fs::write(d.join("é.png"), [1, 2, 3]).unwrap();
        assert_eq!(pack(&d.join("é.png")).unwrap(), [&[6, 0, 0, 0][..], "é.png".as_bytes(), &[1, 2, 3]].concat());
        std::fs::remove_dir_all(d).unwrap();
    }
}
