# Vivah – Matrimonial Biodata Maker (Rust)

Create a professional, traditional Indian matrimonial biodata in **English or Hindi**,
preview it live, and print it or save it as an A4 PDF. One Rust codebase produces a
**website**, a **desktop app** (Windows / macOS / Linux) and an **Android app**.

```
crates/
  biodata-core/   data model, validation, Hindi/English labels, HTML templates (no UI, fully unit-tested)
  biodata-app/    Dioxus 0.7 editor UI (web, desktop and mobile features)
```

## Features

- Traditional layout: invocation at the top (Shri Ganeshaya Namah, Shri Ram, Lakshmi Narayan, Om,
  Ik Onkar, Bismillah, or your own text), photograph beside the details, decorative frame.
- Four templates: Royal Maroon & Gold, Saffron Marigold, Emerald Temple, Classic Minimal.
- English and Hindi (Devanagari) headings and labels; field values can be typed in any script.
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

## Status – please read

Verified here: `biodata-core` builds and passes its 17 unit tests; `biodata-app` type-checks against
Dioxus 0.7.10 with the `web` feature; rendered pages were opened in headless Chrome (screen view and
multi-page A4 PDF) for English and Hindi.

**Not yet run on real devices.** The development sandbox had no wasm target, no WebKitGTK and no Android
SDK, so the interactive app was not launched and the `desktop` / `mobile` builds were not compiled.
Expect to do a first pass of testing on each platform. Known points to check:

- **Print / PDF on Android**: Android WebView has no print dialog from `window.print()`. Use **Download HTML**
  and print from a browser, or use Print / PDF on web and desktop.
- **Downloads on desktop and Android** rely on the webview honouring a `download` link; if a platform blocks
  it, the fix is a small native "save file" call in `crates/biodata-app/src/main.rs` (`download()`).
- **Gallery access on Android** (the photo picker) uses an HTML file input; some WebViews need the
  file-chooser permission wired up by the Android project template.
- **Fonts**: Devanagari/Gurmukhi/Arabic come from fonts installed on the device (Noto, Mangal, Nirmala UI…).
  All current Android, Windows, macOS and Linux desktops ship at least one. For fully identical output
  everywhere, bundle a font such as Noto Serif Devanagari (OFL) and reference it with `@font-face`
  in `render.rs`.

## Extending

- New template: add a variant to `TemplateKind` and a `Theme` in `render.rs`.
- New language: add a `Labels` table in `labels.rs` and a `Language` variant.
- New field: add it to `model.rs`, a row in `render_html`, and an input in `main.rs`.
