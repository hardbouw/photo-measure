# Photo Measure

`index.html` is the whole web app. `android/` is a WebView shell: every build copies `../index.html`
and `../aboutkit/` into the APK's assets (`copyWebApp` in `android/app/build.gradle`). Build with
`./gradlew :app:assembleDebug` (or `assembleRelease`) in `android/`.

## Windows app (`windows/`)

- A native Rust (Tauri 2) program that shows the same `index.html` in WebView2; `build.rs` copies the page in.
  Native parts: `src/main.rs` (window, dialogs, clipboard, links), `src/files.rs` (names and paths, with tests).
  `desktop.js` gives the page `window.DesktopBridge`; in `index.html` it is `DESK`, and everything that needs it is
  in "the Windows app" section or behind `if (DESK)`, so the web and Android versions don't change.
- Build on Windows with `windows\build.ps1` (Rust and the MSVC build tools); it can't be built on the Mac because the
  WebView2 loader is linked in with MSVC. `cargo test` in `windows/` works on the Mac too.
- Its version is in `windows/Cargo.toml` and is separate from Android's. Releases are tagged `windows-v<version>`.
- After changing its libraries, run `python3 windows/licences.py`, then sync AboutKit.
- The page has a strict CSP there (no internet): a new kind of resource needs an entry in `tauri.conf.json`.

## About page

- The About page (Photos → About, or "About Photo Measure" on the start screen) is the shared page from
  AboutKit (`/Users/hardusb/Documents/Coding Projects/AboutKit`), synced into `aboutkit/`; don't edit it there.
- This app's changelog and licences are in `about-page.json`; `about-app.json` is how it appears in the
  other apps' lists. Before each release, update the changelog, keep `APP_VERSION` in `index.html` in step
  with `versionName`, and run
  `python3 -I "/Users/hardusb/Documents/Coding Projects/AboutKit/tools/aboutkit.py" sync "/Users/hardusb/Documents/Coding Projects/Measurements App"`.
- In the Android app, links and mailto: open outside the WebView (`AndroidBridge.openUrl`, and
  `shouldOverrideUrlLoading` in `MainActivity.java`).
