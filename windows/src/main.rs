//! Photo Measure for Windows: a small native program around the shared web app (../index.html).
//! The page draws and edits; this side owns the window, dialogs, files, clipboard and links.
//! desktop.js gives the page these commands as window.DesktopBridge.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;

use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tauri::{
    ipc::{InvokeBody, Request, Response},
    window::Color,
    AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_window_state::StateFlags;

/// Photos waiting to be opened: from the command line, or from a second start of the program.
#[derive(Default)]
struct Opened(Mutex<VecDeque<PathBuf>>);

type Res<T> = Result<T, String>;

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// A command argument sent as a header next to a raw body (percent-encoded: headers are ASCII).
fn header(request: &Request<'_>, name: &str) -> Res<String> {
    let v = request.headers().get(name).ok_or("missing argument")?.to_str().map_err(text)?;
    Ok(percent_encoding::percent_decode_str(v).decode_utf8().map_err(text)?.into_owned())
}

fn body<'a>(request: &'a Request<'_>) -> Res<&'a [u8]> {
    match request.body() {
        InvokeBody::Raw(b) => Ok(b),
        _ => Err("expected bytes".into()),
    }
}

/// Asks where to save. `folder` is where this photo was last saved, else Pictures. "" = cancelled.
#[tauri::command]
async fn pick_save(window: WebviewWindow, name: String, folder: String, png_only: bool) -> Res<String> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title("Save image")
        .set_file_name(files::safe_name(&name));
    if !png_only {
        dialog = dialog.add_filter("JPEG image", &["jpg", "jpeg"]);
    }
    dialog = dialog.add_filter("PNG image", &["png"]);
    let folder = PathBuf::from(folder);
    if folder.is_absolute() && folder.is_dir() {
        dialog = dialog.set_directory(folder);
    } else if let Ok(pictures) = window.path().picture_dir() {
        dialog = dialog.set_directory(pictures);
    }
    Ok(match dialog.save_file().await {
        Some(f) => files::chosen_path(f.path().to_path_buf(), png_only).to_string_lossy().into_owned(),
        None => String::new(),
    })
}

/// Asks for a folder to save several pictures in. "" = cancelled.
#[tauri::command]
async fn pick_folder(window: WebviewWindow) -> Res<String> {
    let mut dialog = rfd::AsyncFileDialog::new().set_parent(&window).set_title("Save the selected photos in");
    if let Ok(pictures) = window.path().picture_dir() {
        dialog = dialog.set_directory(pictures);
    }
    Ok(dialog.pick_folder().await.map(|f| f.path().to_string_lossy().into_owned()).unwrap_or_default())
}

/// Is an earlier save still there, so Save can update it?
#[tauri::command]
fn can_replace(path: String) -> bool {
    let p = Path::new(&path);
    files::is_saveable(p) && p.is_file()
}

/// Writes a finished picture (body) to the header `path`.
#[tauri::command]
async fn write_image(request: Request<'_>) -> Res<()> {
    let path = PathBuf::from(header(&request, "path")?);
    if !files::is_saveable(&path) {
        return Err("Only JPEG and PNG pictures can be saved.".into());
    }
    files::write_whole(&path, body(&request)?).map_err(|e| format!("Could not save the image: {e}"))
}

/// Writes a finished picture into a folder under the header `name`, never over another file.
#[tauri::command]
async fn write_into(request: Request<'_>) -> Res<()> {
    let dir = PathBuf::from(header(&request, "folder")?);
    let path = files::unique_path(&dir, &header(&request, "name")?);
    if !files::is_saveable(&path) {
        return Err("Only JPEG and PNG pictures can be saved.".into());
    }
    files::write_whole(&path, body(&request)?).map_err(|e| format!("Could not save the image: {e}"))
}

fn copy_dir(app: &AppHandle) -> Res<PathBuf> {
    Ok(app.path().app_local_data_dir().map_err(text)?.join("Copied photos"))
}

/// Starts a new batch of pictures to copy. The last batch stays on disk so it can still be pasted
/// after the app closes; this removes it.
#[tauri::command]
async fn copy_begin(app: AppHandle) -> Res<()> {
    let dir = copy_dir(&app)?;
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(text)
}

#[tauri::command]
async fn copy_add(app: AppHandle, request: Request<'_>) -> Res<()> {
    let path = files::unique_path(&copy_dir(&app)?, &header(&request, "name")?);
    files::write_whole(&path, body(&request)?).map_err(|e| format!("Could not prepare the image: {e}"))
}

/// Puts the batch on the clipboard as files, as Explorer does, so they paste into chats, mail and folders.
#[tauri::command]
async fn copy_end(app: AppHandle) -> Res<()> {
    let mut list: Vec<PathBuf> =
        std::fs::read_dir(copy_dir(&app)?).map_err(text)?.filter_map(|e| Some(e.ok()?.path())).collect();
    list.sort();
    let mut clipboard = arboard::Clipboard::new().map_err(text)?;
    clipboard.set().file_list(&list).map_err(|e| format!("Could not copy the photos: {e}"))
}

/// The first photo file on the clipboard (copied in Explorer), packed; empty when there is none.
#[tauri::command]
async fn clipboard_file() -> Res<Response> {
    let list = arboard::Clipboard::new().and_then(|mut c| c.get().file_list()).unwrap_or_default();
    Ok(Response::new(match list.iter().find(|p| files::is_photo(p)) {
        Some(p) => files::pack(p).map_err(text)?,
        None => Vec::new(),
    }))
}

/// The next photo waiting to be opened, packed; empty when there are no more.
#[tauri::command]
async fn next_opened(opened: State<'_, Opened>) -> Res<Response> {
    let next = opened.0.lock().unwrap().pop_front();
    Ok(Response::new(match next {
        Some(p) => files::pack(&p).map_err(|e| format!("Could not open {}: {e}", p.display()))?,
        None => Vec::new(),
    }))
}

/// A yes/no question in a Windows message box.
#[tauri::command]
async fn confirm(window: WebviewWindow, message: String, yes: String) -> bool {
    let answer = rfd::AsyncMessageDialog::new()
        .set_parent(&window)
        .set_title("Photo Measure")
        .set_level(rfd::MessageLevel::Warning)
        .set_description(message)
        .set_buttons(rfd::MessageButtons::OkCancelCustom(yes.clone(), "Cancel".into()))
        .show()
        .await;
    matches!(answer, rfd::MessageDialogResult::Ok) || answer == rfd::MessageDialogResult::Custom(yes)
}

#[tauri::command]
fn set_title(window: WebviewWindow, name: String) {
    let _ = window.set_title(&if name.is_empty() { "Photo Measure".into() } else { format!("{name} - Photo Measure") });
}

/// Hands a link to Windows, which opens it in the browser, mail app or WhatsApp.
fn launch(url: &str) -> Res<()> {
    #[cfg(windows)]
    let mut cmd = {
        let mut c = std::process::Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", url]);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    cmd.spawn().map(|_| ()).map_err(text)
}

#[tauri::command]
fn open_url(url: String) -> Res<()> {
    if !files::is_link(&url) {
        return Err("Only web and e-mail links can be opened.".into());
    }
    launch(&url)
}

/// Opens WhatsApp for Windows; false when it isn't installed.
#[tauri::command]
fn open_whatsapp() -> bool {
    #[cfg(windows)]
    let installed = windows_registry::CLASSES_ROOT.open("whatsapp").is_ok();
    #[cfg(not(windows))]
    let installed = false;
    installed && launch("whatsapp://").is_ok()
}

/// The page has stored the open photo's last changes: the program can end.
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn main_window(app: &AppHandle) -> tauri::Result<()> {
    let version = env!("CARGO_PKG_VERSION");
    let bridge = include_str!("../desktop.js").replace("__VERSION__", version.strip_suffix(".0").unwrap_or(version));
    let dark = Color(0x11, 0x11, 0x13, 0xff);
    // Created hidden: the window-state plugin puts it back where it was before it shows.
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Photo Measure")
        .inner_size(1180.0, 820.0)
        .min_inner_size(520.0, 480.0)
        .center()
        .visible(false)
        .theme(Some(tauri::Theme::Dark)) // the app itself is dark only
        .background_color(dark)
        .initialization_script(bridge)
        .disable_drag_drop_handler() // the page handles dropped photos
        .enable_clipboard_access()
        .zoom_hotkeys_enabled(false) // Ctrl +/- and Ctrl+wheel zoom the photo, not the page
        .browser_accelerator_keys(false) // no F5, Ctrl+P, Ctrl+F…
        .general_autofill_enabled(false)
        .on_navigation(|url| url.scheme() == "tauri" || url.host_str() == Some("tauri.localhost"))
        .build()?;
    let win = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            // Let the page store the last changes, but never hang on it.
            api.prevent_close();
            let _ = win.hide();
            let _ = win.eval("window.__desktopClose ? window.__desktopClose() : window.DesktopBridge.quit()");
            let app = win.app_handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(4));
                app.exit(0);
            });
        }
    });
    window.show()?;
    window.set_focus()
}

/// Windows 11 always has WebView2; an old Windows 10 may not.
fn check_webview2() -> bool {
    if tauri::webview_version().is_ok() {
        return true;
    }
    let answer = rfd::MessageDialog::new()
        .set_title("Photo Measure")
        .set_level(rfd::MessageLevel::Warning)
        .set_description("Photo Measure needs Microsoft's WebView2 Runtime, which is missing on this PC. Open the download page?")
        .set_buttons(rfd::MessageButtons::YesNo)
        .show();
    if answer == rfd::MessageDialogResult::Yes {
        let _ = launch("https://developer.microsoft.com/microsoft-edge/webview2/#download-section");
    }
    false
}

fn main() {
    if !check_webview2() {
        return;
    }
    let cwd = std::env::current_dir().unwrap_or_default();
    let opened = Opened(Mutex::new(files::photos_in_args(std::env::args(), &cwd).into()));
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            app.state::<Opened>().0.lock().unwrap().extend(files::photos_in_args(args, Path::new(&cwd)));
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
                let _ = w.eval("window.__desktopOpen && window.__desktopOpen()");
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .build(),
        )
        .manage(opened)
        .invoke_handler(tauri::generate_handler![
            pick_save, pick_folder, can_replace, write_image, write_into, copy_begin, copy_add, copy_end,
            clipboard_file, next_opened, confirm, set_title, open_url, open_whatsapp, quit
        ])
        .setup(|app| Ok(main_window(app.handle())?))
        .run(tauri::generate_context!())
        .expect("Photo Measure could not start");
}
