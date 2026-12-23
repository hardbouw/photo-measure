# Photo Measure

`index.html` is the whole web app. `android/` is a WebView shell: every build copies `../index.html`
and `../aboutkit/` into the APK's assets (`copyWebApp` in `android/app/build.gradle`). Build with
`./gradlew :app:assembleDebug` (or `assembleRelease`) in `android/`.

## About page

- The About page (Photos → About, or "About Photo Measure" on the start screen) is the shared page from
  AboutKit (`/Users/hardusb/Documents/Coding Projects/AboutKit`), synced into `aboutkit/`; don't edit it there.
- This app's changelog and licences are in `about-page.json`; `about-app.json` is how it appears in the
  other apps' lists. Before each release, update the changelog, keep `APP_VERSION` in `index.html` in step
  with `versionName`, and run
  `python3 -I "/Users/hardusb/Documents/Coding Projects/AboutKit/tools/aboutkit.py" sync "/Users/hardusb/Documents/Coding Projects/Measurements App"`.
- In the Android app, links and mailto: open outside the WebView (`AndroidBridge.openUrl`, and
  `shouldOverrideUrlLoading` in `MainActivity.java`).
