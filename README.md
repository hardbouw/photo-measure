# Photo Measure

Draw measurements, arrows and labels on a photo, then save or share it.

## Description
Photo Measure adds measurement lines with their sizes to a photo, plus arrows, shapes, numbered steps and text. It also crops, straightens and brightens the photo. It runs as an Android app, a Windows app or in any browser, with no account and no uploads: your photos stay on your device.

## Download
| Platform | Download |
|---|---|
| Android 10+ | [PhotoMeasure-1.3.1.apk](https://github.com/hardbouw/photo-measure/releases/download/v1.3.1/PhotoMeasure-1.3.1.apk) |
| Windows 10/11 (x64) | [PhotoMeasure-1.4-windows-x64.exe](https://github.com/hardbouw/photo-measure/releases/download/windows-v1.4/PhotoMeasure-1.4-windows-x64.exe) |
| Web | open `index.html` from this repo in a browser |

All builds are on the [releases page](https://github.com/hardbouw/photo-measure/releases).

- **Android:** allow installing from unknown sources on the phone, then open the APK.
- **Windows:** one program file with nothing to install. It is not signed, so SmartScreen may warn the first time: choose **More info**, then **Run anyway**. It needs Microsoft's WebView2 Runtime, which Windows 11 and up-to-date Windows 10 already have.

## Features
- **Measure:** drag to draw a line and type its size in mm, cm or m, with four line ends, sizes and colours.
- **Draw and text:** arrows, lines, boxes, circles, numbered steps, freehand and labels.
- **Crop:** free, square or circle; rotate, flip, straighten and fix the perspective.
- **Adjust:** exposure, brightness, contrast, saturation, warmth and more, with hold to compare.
- **Photos:** your saved photos stay on the device; select one or several to share on WhatsApp, or copy one to paste into another app.

### On Windows
- **Open:** the Open button, drag and drop, paste (also a file copied in Explorer), Explorer's **Open with**, or a photo dropped on the program's icon.
- **Save:** asks where the first time, as JPEG or PNG; after that Ctrl+S updates the same file. Your original photo is never changed.
- **Several photos:** Ctrl+click or Shift+click in Photos, then copy them as files, save them all to a folder, or open WhatsApp with them on the clipboard.
- **Keys:** Ctrl+O open, Ctrl+S save, Ctrl+Shift+S save as, Ctrl+C copy, Ctrl+V paste, Ctrl+Z / Ctrl+Y undo and redo, Delete, Ctrl+0 / + / − zoom, M D T C A for the five tools, F1 About.

## Screenshots
![Measurements drawn on a made-up picture of a table](docs/screenshots/desktop-measure.png)

![The Windows app](docs/screenshots/windows.png)

## Project structure
```
photo-measure/
├── index.html        # the whole web app
├── aboutkit/         # the About page shared with my other apps (copied in)
├── android/          # WebView shell; every build copies in ../index.html and ../aboutkit
├── windows/          # Windows program (Rust, Tauri) around the same page
├── releases/         # signed APK, Windows program
├── licenses/         # licence texts of the Windows app's libraries
├── about-page.json   # changelog and licences for the About page
└── CLAUDE.md         # working notes
```

## Build & run locally
Web: open `index.html`, or serve the folder with `python3 -m http.server 5173`.

Android (needs the Android SDK and a JDK 17 or newer):

```bash
cd android && ./gradlew :app:assembleDebug
```

Windows (on a Windows PC with Rust and the Visual Studio C++ build tools):

```powershell
powershell -ExecutionPolicy Bypass -File windows\build.ps1
```

It runs the tests and writes `releases\windows\PhotoMeasure-<version>-windows-x64.exe`.

An Android release build is signed with `android/release.keystore` and `android/keystore.properties`, which are never in the repo.

## About
Photo Measure is a free app by Hardus Bouwer. Everything stays on your device.

- **Support my work:** a small gift keeps these apps free. Pay any amount with PayShap (ShapID `0723755590@fnb`), or e-mail for bank details.
- **Get in touch:** [apps@hbit.co.za](mailto:apps@hbit.co.za) · [hbit.co.za](https://hbit.co.za). Questions, ideas or a bug? No sign-up, it goes straight to me.
- **Built with Claude:** designed and directed by Hardus Bouwer; the code was written with Claude Code by Anthropic.
- **More apps:** Free: [Disk Scout](https://github.com/hardbouw/diskscout), [DroidDeck](https://github.com/hardbouw/droiddeck), [Photo Measure](https://github.com/hardbouw/photo-measure), [ImagePrinter](https://github.com/hardbouw/ImagePrinter), [PhotoMark](https://github.com/hardbouw/photomark), [ReaderDeck](https://github.com/hardbouw/readerdeck), [Sonoff Dashboard](https://github.com/hardbouw/sonoff-dashboard), [ScanDeck](https://github.com/hardbouw/scandeck), [CodeDeck](https://github.com/hardbouw/codedeck), [SpeedDeck](https://github.com/hardbouw/speeddeck), [Keyboard Cleaner](https://github.com/hardbouw/keyboard-cleaner), WatchDesk, YoutubeDeck. For businesses: ServiceDeck, Toolify, MailDeck.
- **Need a custom app?** [E-mail me](mailto:apps@hbit.co.za?subject=I%20need%20a%20custom%20app).
- **Changelog:** in the app’s About page (`about-page.json`).

## Licence
[MIT](LICENSE). Third-party software it uses or includes keeps its own licences, listed on the app's About page.

## Author
Hardus Bouwer ([hardbouw](https://github.com/hardbouw)).
