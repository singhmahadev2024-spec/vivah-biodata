# Changelog

## Unreleased
- **Settings (⚙, all platforms):** colour theme Auto / Light / Dark, plus one-file backup of all saved biodatas and restore on another phone or browser (nothing is overwritten).
- **Android:** optional app lock (fingerprint, PIN or pattern; asks again after 30 s away), a daily reminder notification at a time you pick (survives restarts), and home-screen shortcuts (press and hold the icon: New biodata, My biodatas, Share app).
- **Admin panel:** team accounts with roles and fine-grained permissions (view / edit / delete activity, view / edit / publish the website, manage accounts), an audit log of every admin action, and an overview of all server routes.
- **Marketing website:** the server now serves a professional, mobile-friendly site (Home, Download, Contact, Privacy) built from editable modules. Edit pages, add/reorder/hide modules, preview, publish, and restore earlier versions from the admin panel; site-wide branding, links and SEO are editable too.
- **Android: PDF now saves reliably.** “PDF file” builds a real, text-selectable PDF inside the app (no print dialog, no need to open the preview first) and saves it to Downloads/Vivah Biodata. If a phone cannot do that, the print dialog opens automatically as a fallback.
- **Android notifications:** every saved PDF / picture / backup posts a notification with the file name and its folder; tap it to open the file, or use its Share button. (Android 13+ asks for the notification permission once.) A “Saved ✓” window in the app shows the same location with Open / Share / WhatsApp / Telegram buttons.
- **Share dialog:** send the PDF through the share sheet, WhatsApp, Telegram, Messenger or Gmail, or send the text through WhatsApp, Telegram, SMS, e-mail, any other app, or copy it. In browsers that can share files the PDF is attached too.
- **Fixed in-app updates:** the app now carries the real release version (it was always 0.5.0, so it kept offering the same update) and Android gets a rising versionCode so a new APK installs over the old one.
- Optional 32-bit ARM build no longer turns the whole run red; flaky Gradle downloads are retried.
- New download page (`/download.html` on the website): picks the right file for the visitor's device, share button, copy link and QR code. "Share the app" button in Menu → Updates.
- Release notes now start with the download link. Default release version is now 0.6.0.
- 100 more Ganesha designs, each in its own colour, plus a 20-colour palette to recolour the top Ganesha or the faint background Ganesha.
- Real drop-down lists for complexion, body type, blood group, marital status, religion, diet, mother tongue, horoscope fields, family type (with "Other…" for anything else).
- Date of birth, time of birth, height and weight are now picked from drop-downs and printed in one clean format (DD/MM/YYYY, 07:12 AM, 5 ft 7 in (170 cm), 67 kg).
- Education: up to 6 qualifications (course + college/year).
- Family: up to 6 brothers (with wife and occupations), 6 sisters (with husband and occupations) and 6 children.
- Up to 6 extra fields, with editable names, in every section (personal, about, horoscope, education, family, expectations, contact, additional).
- Four new Ganesha designs for the emblem and the faint background watermark: Sun rays, Mandala, Lotus halo, Shrine frame (vector, drawn from the existing artwork, so they stay sharp and take the theme colour).
- App icon: custom Ganesha launcher icon on Android (adaptive + legacy), favicon for the web app, window icon on desktop.
- Menu, bottom-bar and drawer icons restored on phones.
- Android APK is now a proper release build (not debuggable) with the app icon; CI checks this.

## 0.5.0

- **Updates** (menu → Updates, desktop top bar → Updates): checks the latest GitHub release. Android downloads the new APK in the background (optional automatic daily check, Wi-Fi-only switch) and opens Android's installer; desktop opens the right installer download; the website offers "reload to get the newest version". The app also checks by itself at most twice a day.
- **Android Print / Save / PDF fixed**: the release build's code shrinker (R8) was removing the native bridge methods, so those buttons did nothing. Keep-rules added, and CI now fails the build if the bridge, app name, install permission or CPU libraries are missing.
- The Android shell uses plain text labels (no icon glyphs). Pinch-zooming no longer scales the app bar, side menu and bottom bar; use the zoom buttons in Preview.
- Android app name is now "Vivah Biodata" (custom manifest).

## 0.4.0

- Android-style app shell on phones: top app bar, navigation drawer (side menu) with icons, bottom navigation (Edit / Preview / Templates / Save), larger edit fields and spacing, safe-area aware.
- 32-bit ARM phones: patched `manganis` (vendor/) so the APK can include 32-bit code (many budget phones are 32-bit).
- Admin panel: **live visitors** (header counter, overview card, 15 min / 1 h counts, by device) fed by a once-a-minute "still here" ping from opted-in apps; new **Earnings** tab (add/delete entries in ₹, totals today / 7 d / 30 d / all time, by source, per day, CSV export). Earnings are kept until deleted – the 7-day cleanup never touches them.
- The website is installable as an app on phones (web manifest + icons).
- One Ganesha design can now be applied to both the page top and the faint background (on by default); the 24 decorated designs are also listed for the background.
- Android downloads are a single `Vivah-Biodata.apk`; intermediate per-architecture files are no longer published.
- Separate **Preview** and **Print** buttons in the top bar.
- Android builds now use one fixed sideload key, so new builds install over the previous one (uninstall pre-0.4.0 builds once). CI also prints the APK's package, SDK and native-code info.
- Android: one universal `Vivah-Biodata.apk` (arm64 + x86_64) instead of separate per-architecture files.
- 6 new templates with a large Ganesha as the page background (Dawn, Temple, Midnight, Lotus, Emerald, Ivory Line) - 32 designs in total.
- New `biodata-server`: event collector and password-protected admin panel (overview, live events, sessions, delete/purge, CSV export). Data is deleted automatically after 7 days. See ADMIN.md.
- Opt-in anonymous usage statistics in the apps (only active when built with `VIVAH_ANALYTICS_URL`); biodata content is never sent.

## 0.3.0
- 100 generated decorated Ganesha designs (10 shapes × 10 trims), usable on the page top and as the faint background; browser dialog in the editor.
- 20 hand-built decorated designs, 4 earlier ones, 9 colour themes, 13 more templates (26 in total).
- "PDF file" export that builds the PDF inside the app (no print dialog); desktop app now saves files to Downloads/Vivah Biodata.
- Signed, installable Android APK from CI; see ANDROID.md.
- Release can be published from the Actions tab (Run workflow → "Also publish a GitHub Release").

## 0.2.0
- 23 languages, template gallery, undo/redo, PNG export, A4/Letter, translated app menus, native Android bridge.
