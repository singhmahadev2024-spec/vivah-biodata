# Vivah – Matrimonial Biodata Maker (Rust)

Create a professional, traditional Indian matrimonial biodata in **English or any of the 22 scheduled Indian languages**,
preview it live, and print it or save it as an A4 or US Letter PDF. One Rust codebase produces a
**website**, a **desktop app** (Windows / macOS / Linux) and an **Android app**.

```
crates/
  biodata-core/   data model, validation, Hindi/English labels, HTML templates (no UI, fully unit-tested)
  biodata-app/    Dioxus 0.7 editor UI (web, desktop and mobile features)
```

## Features

- Traditional layout: invocation at the top (Shri Ganeshaya Namah, Shri Ram, Lakshmi Narayan, Om,
  Ik Onkar, Bismillah, or your own text), photograph beside the details, decorative frame.
- 23 languages (English + all 22 scheduled languages). Printed field names are translated for 19 of them
  (machine-assisted – native-speaker review welcome; see `labels_more.rs`); Santali and Manipuri print English
  field names but accept values in Ol Chiki / Meitei Mayek. Optional *phonetic typing* (type `namaste ` → नमस्ते)
  for Devanagari, Bengali, Gurmukhi, Gujarati, Odia, Tamil, Telugu, Kannada and Malayalam.
- 26 designs × 9 colour themes × with/without photo (Royal, Traditional, Floral, Modern, Regional, Minimal), browsable by category in the template gallery. Backgrounds are vector
  artwork traced from the supplied Ganesha images (sharp at any print size), frames and watermarks repeat on every page.
- One-tap **PDF file** (built inside the app, no print dialog – works on Android, desktop and web). Desktop saves go to Downloads/Vivah Biodata.
- Pick any Ganesha artwork – 7 images plus 124 decorated designs (24 hand-built – medallion, temple arch, torana, twin diyas, rosette, sun burst … – and 100 generated: 10 outline shapes × 10 trims) – separately for the page top and the faint watermark separately for the page top and the faint watermark, independent of the template.
- Every field is printed on its own line, grouped by section (Personal, Horoscope, Education, Family, Contact);
  rows never split across pages and the on-screen preview paginates exactly like the PDF.
- Save & share: Print/PDF, standalone HTML, JSON backup, plain text, copy, WhatsApp, system share, email,
  PNG image, plus a local library of several biodatas. Undo / redo (↶ ↷) for all edits.
- App menus are translated for 13 languages (machine-assisted) and follow the biodata language.
- Android: native Kotlin bridge (`android/MainActivity.kt`) for save-to-Downloads, share and system print;
  untested on a physical device. US Letter uses the A4 artwork stretched slightly.
- Layered code: `biodata-core` (domain) → `state` (view-model) → `platform` (the only JS/host adapters) → `views`.
- Sections: personal, horoscope (rashi, nakshatra, charan, manglik, gan, nadi), education & profession,
  family (including maternal uncle), partner expectations, contact, plus your own extra rows.
- Photo upload with automatic downscaling; the photo never leaves the device.
- Checks: required name, valid DOB (DD/MM/YYYY), age shown next to DOB, legal marriage age warning
  (21 male / 18 female), Indian mobile number and email sanity checks.
- Autosaves to local storage; **Save .json** / **Open…** to move a biodata between devices.
- **Download HTML** (standalone file) and **Print / PDF** use the exact same renderer as the preview.
  Multi-page output repeats the border on every A4 page.
- Empty fields and empty sections are left out automatically.

## Run it

Install the Dioxus CLI once:

```sh
cargo install dioxus-cli --locked      # provides `dx`
rustup target add wasm32-unknown-unknown
```

| Target  | Develop                                                    | Release build                                  |
|---------|------------------------------------------------------------|------------------------------------------------|
| Web     | `cd crates/biodata-app && dx serve --web`                  | `dx bundle --web --release` → static `public/` |
| Desktop | `cd crates/biodata-app && dx serve --desktop`              | `dx bundle --desktop --release`                |
| Android | `cd crates/biodata-app && dx serve --android`              | `dx bundle --android --release`                |

**Linux desktop** needs the WebKitGTK development packages
(Debian/Ubuntu: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev libayatana-appindicator3-dev`).
**Android** needs Android Studio with the SDK, command-line tools, NDK (side by side) and CMake, the
`JAVA_HOME` / `ANDROID_HOME` / `NDK_HOME` variables set, and:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

The web build is plain static files, so it can be hosted on any static host (Netlify, Cloudflare Pages, GitHub Pages, S3…).

### Without any UI toolchain

```sh
cargo test -p biodata-core                                   # run the test-suite
cargo run -p biodata-core --example export -- out            # render the sample in all 4 templates × 2 languages
cargo run -p biodata-core --example export -- out me.json 09/12/2026   # render a saved .json
```

## Downloads (built automatically)

Every push to `main` runs **Actions → Build all platforms** and produces these files
(open the run and scroll to *Artifacts*). Pushing a tag such as `v0.1.0` also publishes them on the
**Releases** page.

| Platform | File | Notes |
|---|---|---|
| Web | `vivah-biodata-web.zip` | Static site; upload to any host. Also deployed to GitHub Pages (see below). |
| Windows | `vivah-biodata-windows-x86_64.exe`, `BiodataApp_*_x64-setup.exe` | Portable exe (3 MB, needs the WebView2 runtime that ships with Windows 10/11) or the full installer. |
| macOS (Apple Silicon) | `BiodataApp_*_aarch64.dmg` | Not notarised: right-click → Open the first time. |
| Linux | `biodata-app_*_x86_64.AppImage`, `vivah-biodata-linux-x86_64` | AppImage runs anywhere; the plain binary needs `libwebkit2gtk-4.1`. |
| Android (phones) | `vivah-biodata-android-arm64.apk` | Debug-signed, so you can sideload it (enable "install unknown apps"). |
| Android (emulator) | `vivah-biodata-android-x86_64-emulator.apk` | For the Android emulator / x86 devices only. |
| Android (Play Store) | `vivah-biodata-android-arm64.aab` | **Unsigned**; sign it with your own upload key before submitting to Google Play. |

**Enable the website on GitHub Pages (one-time):** repository *Settings → Pages → Build and deployment →
Source: GitHub Actions*. The next push to `main` publishes the site at
`https://<user>.github.io/vivah-biodata/`.

## Status

All six build jobs pass in CI (web, Linux, Windows, macOS, Android arm64 and x86_64) and the core test-suite
passes. The Linux desktop build was also launched in a virtual display and rendered the editor, live
preview and restored autosave correctly. The **Windows, macOS, web and Android builds compile but have not been
run by a person yet**, so expect a first pass of testing on each. Known points to check:

- **Print / PDF on Android**: Android WebView has no print dialog from `window.print()`. Use **Download HTML**
  and print from a browser, or use Print / PDF on web and desktop.
- **Downloads on desktop and Android** rely on the webview honouring a `download` link; if a platform blocks
  it, the fix is a small native "save file" call in `crates/biodata-app/src/main.rs` (`download()`).
- **Photo picker on Android** uses an HTML file input; some WebViews need extra file-chooser wiring in the
  generated Android project.
- **Fonts**: Devanagari/Gurmukhi/Arabic come from fonts installed on the device (Noto, Mangal, Nirmala UI…).
  For fully identical output everywhere, bundle a font such as Noto Serif Devanagari (OFL) with `@font-face`.
- **Windows installer size** (~250 MB) is because the installer embeds the WebView2 runtime; use the portable
  exe if that is a concern.
- **No custom app icon yet**: the default Dioxus icon is used on every platform.

## Extending

- New template: add a variant to `TemplateKind` and a `Theme` in `render.rs`.
- New language: add a `Labels` table in `labels.rs` and a `Language` variant.
- New field: add it to `model.rs`, a row in `render_html`, and an input in `main.rs`.

## Licence

Source code is dual-licensed under **MIT OR GPL-3.0-only** – use either; see `LICENSE-MIT` and `LICENSE-GPL-3.0`.
The deity artwork in `assets/` was supplied by the project owner and is **not** covered by those licences
(see `NOTICE`); replace it with artwork you hold rights to before commercial redistribution.
`tools/process_assets.py` rebuilds the motifs and `tools/gen_thumbnails.sh` the gallery thumbnails.


Android install and signing: see [ANDROID.md](ANDROID.md).
