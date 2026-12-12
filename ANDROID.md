# Android app

The Android app is built by GitHub Actions (workflow **Build all platforms**) on every push to `main`.

## Install on your phone (sideload)
There is **one app for every phone**: `Vivah-Biodata.apk` contains 64-bit ARM, 32-bit ARM and x86_64 code, so the same file installs on any Android 7.0+ phone, tablet or emulator.
1. Open the repository on GitHub → **Actions** → the latest green **Build all platforms** run (or the **Releases** page).
2. Under **Artifacts** download **Vivah-Biodata-Android** and unzip it.
3. Copy `Vivah-Biodata.apk` to the phone, open it and allow "install unknown apps" when asked.

`Vivah-Biodata-PlayStore-arm64.aab` in the same download is the Play Store bundle.

## Signing key (recommended, one-time)
Without a key the workflow signs with a throw-away one, so each new build must be installed after
uninstalling the old one. To keep updates installing over each other (and for the Play Store):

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
