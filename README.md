# Photo Measure

Draw measurements, arrows and labels on a photo, then save or share it.

## Description
Photo Measure adds measurement lines with their sizes to a photo, plus arrows, shapes, numbered steps and text. It also crops, straightens and brightens the photo. It runs as an Android app or in any browser, with no account and no uploads: your photos stay on your device.

## Download
| Platform | Download |
|---|---|
| Android 10+ | [PhotoMeasure-1.3.1.apk](https://github.com/hardbouw/photo-measure/releases/download/v1.3.1/PhotoMeasure-1.3.1.apk) |
| Web | open `index.html` from this repo in a browser |

All builds are on the [releases page](https://github.com/hardbouw/photo-measure/releases). Allow installing from unknown sources on the phone, then open the APK.

## Features
- **Measure:** drag to draw a line and type its size in mm, cm or m, with four line ends, sizes and colours.
- **Draw and text:** arrows, lines, boxes, circles, numbered steps, freehand and labels.
- **Crop:** free, square or circle; rotate, flip, straighten and fix the perspective.
- **Adjust:** exposure, brightness, contrast, saturation, warmth and more, with hold to compare.
- **Photos:** your saved photos stay on the device; select one or several to share on WhatsApp, or copy one to paste into another app.

## Screenshots
![Measurements drawn on a made-up picture of a table](docs/screenshots/desktop-measure.png)

## Project structure
```
photo-measure/
├── index.html        # the whole web app
├── aboutkit/         # the About page shared with my other apps (copied in)
├── android/          # WebView shell; every build copies in ../index.html and ../aboutkit
├── releases/android/ # signed APK
├── about-page.json   # changelog and licences for the About page
└── CLAUDE.md         # working notes
```

## Build & run locally
Web: open `index.html`, or serve the folder with `python3 -m http.server 5173`.

Android (needs the Android SDK and a JDK 17 or newer):

```bash
cd android && ./gradlew :app:assembleDebug
```

A release build is signed with `android/release.keystore` and `android/keystore.properties`, which are never in the repo.

## About
Photo Measure is a free app by Hardus Bouwer. Everything stays on your phone.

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
