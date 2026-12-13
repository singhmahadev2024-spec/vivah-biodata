# Android app

The Android app is built by GitHub Actions (workflow **Build all platforms**) on every push to `main`.

## Install on your phone (sideload)
There is **one app for every phone**: `Vivah-Biodata.apk` contains 64-bit ARM (most phones), 32-bit ARM (budget and older phones) and x86_64 (emulators, Chromebooks) code, so the same file installs on any Android 7.0+ device. 32-bit phones are covered too (the file also contains 32-bit ARM code).
1. Open the repository on GitHub → **Actions** → the latest green **Build all platforms** run (or the **Releases** page).
2. Under **Artifacts** download **Vivah-Biodata-Android-APK** and unzip it.
3. Copy `Vivah-Biodata.apk` to the phone, open it and allow "install unknown apps" when asked.

The Play Store bundle (`.aab`) is a separate artifact for developers - ignore it for sideloading.

## Easiest option: install from the browser (no APK)
Open the website in Chrome on the phone, tap the ⋮ menu → **Install app** (or **Add to Home screen**). It becomes an app icon, works on every Android version Chrome supports, never says "App not installed", and updates itself.

## If the install fails ("App not installed")
Android refuses to install over an app signed with a different key. Builds before v0.4.0 used a random key each time, so **uninstall any older Vivah Biodata first**, then install the new APK. From now on every build uses the same key (`android/sideload.jks`, public), so later builds update in place. Also check the phone has free space and that the file downloaded completely (~30-60 MB).

## Your own signing key (recommended for the Play Store)
To sign with a private key instead:

```
keytool -genkeypair -keystore release.jks -alias vivah -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 release.jks      # copy the output
```
Add three repository secrets (Settings → Secrets and variables → Actions):
`ANDROID_KEYSTORE_BASE64` (the base64 text), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` (`vivah`).
Use the same password for the store and the key. **Back up `release.jks` – if you lose it you can
never update the app on the Play Store.**

## How the app works on Android
The Rust/Dioxus UI runs in the system WebView. Things a WebView cannot do alone are provided by
`crates/biodata-app/android/MainActivity.kt`: saving files to Downloads/Vivah Biodata, the share sheet,
clipboard, opening links and system printing. "PDF file" in *Save & share* builds the PDF inside the app
and saves it with no print dialog.

Requirements: Android 7.0 (API 24) or newer.

## Updating the app
Menu → **Updates** → *Check for updates*. If a newer release exists, tap *Download update* (it downloads in the background) and then *Install update*. Turn on *Download updates automatically in the background* to let the app check about once a day, even when closed, and have the update ready. Android always shows its own confirmation before installing, so the final tap is yours (apps cannot silently install themselves). The first time, Android asks you to allow "Install unknown apps" for Vivah Biodata. Updates only install over an app signed with the same key (see above).
