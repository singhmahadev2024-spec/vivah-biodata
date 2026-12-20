package dev.dioxus.main

import android.app.AlarmManager
import android.app.DownloadManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.ContentProvider
import android.content.pm.PackageManager
import android.database.Cursor
import android.database.MatrixCursor
import android.graphics.drawable.Icon
import android.app.KeyguardManager
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.TextView
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.print.PrintAttributes
import android.print.PrintManager
import android.provider.MediaStore
import android.util.Base64
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.provider.Settings
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL

// Must match `identifier` in Dioxus.toml (dx generates BuildConfig in that package).
typealias BuildConfig = com.vivahbiodata.app.BuildConfig

/**
 * Android's WebView has no print dialog, no blob downloads and no share sheet, so the
 * Rust/Dioxus UI calls these native services through `window.AndroidNative` instead:
 *  - printing      -> PrintManager (Save as PDF / any installed printer)
 *  - saving files  -> MediaStore Downloads (scoped storage, no permission needed)
 *  - sharing/links -> Intents
 *  - clipboard     -> ClipboardManager
 * Every method is safe to call from the WebView thread and does UI work on the main thread.
 */
class MainActivity : WryActivity() {
    private var printView: WebView? = null
    /** Set by a home-screen shortcut ("new", "saved", "share"); the web app reads it once through launchAction(). */
    @Volatile private var pendingAction = ""
    private var lockCover: View? = null
    private var lastPause = 0L

    private fun captureAction(i: Intent?) {
        val a = i?.data?.takeIf { it.scheme == "vivah" }?.host ?: i?.getStringExtra("vb_action") ?: return
        if (a == "new" || a == "saved" || a == "share") pendingAction = a
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        captureAction(intent)
        if (AppLock.enabled(this)) showLock()
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        captureAction(intent)
    }

    override fun onPause() {
        lastPause = System.currentTimeMillis()
        super.onPause()
    }

    override fun onResume() {
        super.onResume()
        if (lockCover == null && AppLock.enabled(this) && lastPause > 0 && System.currentTimeMillis() - lastPause > 30_000) showLock()
    }

    /** Covers the app until the phone's own fingerprint / PIN / pattern screen is passed. */
    private fun showLock() {
        try {
            if (lockCover == null) {
                val root = window.decorView as ViewGroup
                val v = FrameLayout(this)
                v.setBackgroundColor(Color.parseColor("#7a1f2e"))
                v.isClickable = true
                val t = TextView(this)
                t.text = "🔒  Vivah Biodata is locked\n\nTap to unlock"
                t.setTextColor(Color.parseColor("#fff1cf"))
                t.textSize = 20f
                t.gravity = Gravity.CENTER
                v.addView(t, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
                v.setOnClickListener { askCredential() }
                root.addView(v, ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
                lockCover = v
            }
            askCredential()
        } catch (_: Exception) { unlock() }
    }

    private fun askCredential() {
        try {
            val km = getSystemService(Context.KEYGUARD_SERVICE) as KeyguardManager
            @Suppress("DEPRECATION")
            val i = km.createConfirmDeviceCredentialIntent("Vivah Biodata", "Unlock to see your biodata")
            if (i == null) { unlock(); return }
            @Suppress("DEPRECATION")
            startActivityForResult(i, 4711)
        } catch (_: Exception) { unlock() }
    }

    private fun unlock() {
        val v = lockCover ?: return
        (v.parent as? ViewGroup)?.removeView(v)
        lockCover = null
    }

    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 4711 && resultCode == RESULT_OK) unlock()
    }

    override fun onWebViewCreate(webView: WebView) {
        Updater.schedule(this, Updater.prefs(this).getBoolean("auto", false))
        webView.addJavascriptInterface(NativeBridge(), "AndroidNative")
    }

    private fun toast(msg: String) = runOnUiThread { Toast.makeText(this, msg, Toast.LENGTH_LONG).show() }

    inner class NativeBridge {
        @JavascriptInterface
        fun available(): Boolean = true

        /** Home-screen shortcut waiting to be handled ("new", "saved", "share" or ""). Returned once. */
        @JavascriptInterface
        fun launchAction(): String { val a = pendingAction; pendingAction = ""; return a }

        /** "yes" when the phone has a screen lock that can protect the app. */
        @JavascriptInterface
        fun lockSupported(): String = if (AppLock.secure(this@MainActivity)) "yes" else "no"

        @JavascriptInterface
        fun lockEnabled(): String = if (AppLock.enabled(this@MainActivity)) "yes" else "no"

        @JavascriptInterface
        fun setLock(on: Boolean): String {
            if (on && !AppLock.secure(this@MainActivity)) return "nolock"
            AppLock.set(this@MainActivity, on)
            return if (on) "yes" else "no"
        }

        @JavascriptInterface
        fun reminderHour(): String = Reminder.hour(this@MainActivity).toString()

        @JavascriptInterface
        fun setReminder(on: Boolean, hour: Int): String {
            if (on) askNotifyPermission()
            Reminder.set(this@MainActivity, on, hour)
            return if (on) "yes" else "no"
        }

        /** Saves [text] (UTF-8) under Downloads/Vivah Biodata; returns "ok:<where>" or "error:<why>". */
        @JavascriptInterface
        fun saveText(name: String, mime: String, text: String): String =
            save(name, mime, text.toByteArray(Charsets.UTF_8))

        /** Same for binary data (PNG, PDF) passed as base64. */
        @JavascriptInterface
        fun saveBase64(name: String, mime: String, base64: String): String =
            try { save(name, mime, Base64.decode(base64, Base64.DEFAULT)) } catch (e: IllegalArgumentException) { "error:bad data" }

        @JavascriptInterface
        fun shareText(title: String, text: String): Boolean {
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_SUBJECT, title)
                putExtra(Intent.EXTRA_TEXT, text)
            }
            runOnUiThread { startActivity(Intent.createChooser(send, title)) }
            return true
        }

        /** Only web, mail and WhatsApp links are opened. */
        @JavascriptInterface
        fun openUrl(url: String): Boolean {
            val uri = Uri.parse(url)
            if (uri.scheme !in listOf("https", "http", "mailto", "sms")) return false
            runOnUiThread {
                try { startActivity(Intent(Intent.ACTION_VIEW, uri)) }
                catch (e: Exception) { toast("No app found to open this link") }
            }
            return true
        }

        @JavascriptInterface
        fun copyText(text: String): Boolean {
            runOnUiThread {
                val cm = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                cm.setPrimaryClip(ClipData.newPlainText("Biodata", text))
            }
            return true
        }

        /** Opens Android's print UI (choose "Save as PDF" or a printer) for a full HTML document. */
        @JavascriptInterface
        fun printHtml(jobName: String, html: String, paper: String): Boolean {
            runOnUiThread {
                val wv = WebView(this@MainActivity)
                printView = wv // keep alive until the job has been handed over
                wv.webViewClient = object : WebViewClient() {
                    override fun onPageFinished(view: WebView, url: String?) {
                        val pm = getSystemService(Context.PRINT_SERVICE) as PrintManager
                        val size = if (paper == "letter") PrintAttributes.MediaSize.NA_LETTER
                                   else PrintAttributes.MediaSize.ISO_A4
                        val attrs = PrintAttributes.Builder()
                            .setMediaSize(size)
                            .setMinMargins(PrintAttributes.Margins.NO_MARGINS)
                            .build()
                        pm.print(jobName, view.createPrintDocumentAdapter(jobName), attrs)
                    }
                }
                wv.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null)
            }
            return true
        }

        // ───────────── updates ─────────────

        @JavascriptInterface
        fun appVersion(): String = Updater.currentVersion(this@MainActivity)

        /** Starts a background download (Android's DownloadManager keeps going when the app is closed). */
        @JavascriptInterface
        fun downloadUpdate(url: String, wifiOnly: Boolean): String =
            try { Updater.enqueue(this@MainActivity, url, wifiOnly); "ok" } catch (e: Exception) { "error:${e.message}" }

        /** "idle", "downloading:<percent>", "ready" or "failed". */
        @JavascriptInterface
        fun updateStatus(): String = Updater.status(this@MainActivity)

        /** Opens Android's installer for the downloaded update. Returns "ok", "needs_permission" or "error:…". */
        @JavascriptInterface
        fun installUpdate(): String = Updater.install(this@MainActivity)

        /** Turns the daily background check (+ automatic download) on or off. */
        @JavascriptInterface
        fun setAutoUpdate(on: Boolean, wifiOnly: Boolean): Boolean {
            Updater.prefs(this@MainActivity).edit().putBoolean("auto", on).putBoolean("wifi_only", wifiOnly).apply()
            Updater.schedule(this@MainActivity, on)
            return true
        }

        // ───────────── PDF without the print dialog ─────────────

        /**
         * Starts building a PDF from [html] in the background (no print dialog). Poll [pdfStatus] with the same
         * [id]: "pending", "ok:<where>|<uri>" or "error:<why>" ("error:nohelper" = use the print dialog instead).
         */
        @JavascriptInterface
        fun makePdf(id: String, name: String, html: String, paper: String): Boolean {
            pdfJobs[id] = "pending"
            runOnUiThread {
                try {
                    val wv = WebView(this@MainActivity)
                    printView = wv
                    var started = false
                    wv.webViewClient = object : WebViewClient() {
                        override fun onPageFinished(view: WebView, url: String?) {
                            if (started) return
                            started = true
                            // a short pause so fonts and the background pictures are painted
                            Handler(Looper.getMainLooper()).postDelayed({ writePdf(id, name, paper, view) }, 500)
                        }
                    }
                    wv.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null)
                } catch (e: Exception) {
                    pdfJobs[id] = "error:${e.message}"
                }
            }
            return true
        }

        @JavascriptInterface
        fun pdfStatus(id: String): String = pdfJobs[id] ?: "error:unknown job"

        /** Opens a saved file with whatever app handles it. */
        @JavascriptInterface
        fun openFile(uri: String, mime: String): Boolean {
            if (uri.isEmpty()) return false
            runOnUiThread {
                try {
                    startActivity(Intent(Intent.ACTION_VIEW).apply {
                        setDataAndType(Uri.parse(uri), mime)
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    })
                } catch (e: Exception) {
                    toast("No app found to open this file")
                }
            }
            return true
        }

        /** Shares a saved file; [pkg] targets one app (WhatsApp, Telegram…), empty shows the share sheet. */
        @JavascriptInterface
        fun shareFile(uri: String, mime: String, title: String, text: String, pkg: String): Boolean {
            if (uri.isEmpty()) return false
            runOnUiThread {
                val u = Uri.parse(uri)
                val send = Intent(Intent.ACTION_SEND).apply {
                    type = mime
                    putExtra(Intent.EXTRA_STREAM, u)
                    putExtra(Intent.EXTRA_SUBJECT, title)
                    if (text.isNotEmpty()) putExtra(Intent.EXTRA_TEXT, text)
                    clipData = ClipData.newRawUri(title, u)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                try {
                    if (pkg.isEmpty()) startActivity(Intent.createChooser(send, title))
                    else startActivity(Intent(send).setPackage(pkg))
                } catch (e: Exception) {
                    if (pkg.isNotEmpty()) {
                        toast("That app isn't installed – choose another one")
                        try { startActivity(Intent.createChooser(send, title)) } catch (_: Exception) { }
                    } else toast("Couldn't open the share sheet")
                }
            }
            return true
        }

        private fun save(name: String, mime: String, bytes: ByteArray): String =
            try {
                val s = store(name, mime, bytes)
                toast("Saved: ${s.where}")
                notifySaved(s, mime)
                "ok:${s.where}|${s.uri ?: ""}"
            } catch (e: Exception) {
                toast("Couldn't save: ${e.message}")
                "error:${e.message}"
            }
    }

    private class Saved(val where: String, val uri: Uri?, val name: String)

    private val pdfJobs = java.util.concurrent.ConcurrentHashMap<String, String>()

    /** Writes the bytes under Downloads/Vivah Biodata (scoped storage, no permission needed). */
    private fun store(name: String, mime: String, bytes: ByteArray): Saved {
        val safe = name.replace(Regex("[^A-Za-z0-9._-]"), "_")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, safe)
                put(MediaStore.MediaColumns.MIME_TYPE, mime)
                put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/Vivah Biodata")
            }
            val uri = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
                ?: throw IllegalStateException("could not create file")
            contentResolver.openOutputStream(uri)?.use { it.write(bytes) }
                ?: throw IllegalStateException("could not open file")
            // Android renames duplicates ("name (1).pdf"): show the real name
            var shown = safe
            try {
                contentResolver.query(uri, arrayOf(MediaStore.MediaColumns.DISPLAY_NAME), null, null, null)?.use {
                    if (it.moveToFirst()) shown = it.getString(0) ?: safe
                }
            } catch (_: Exception) { }
            return Saved("Downloads/Vivah Biodata/$shown", uri, shown)
        }
        // Android 7–9: the app's own folder, shared through FileShareProvider
        val dir = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: filesDir
        var f = File(dir, safe)
        var n = 2
        while (f.exists()) { f = File(dir, safe.substringBeforeLast('.') + "-$n." + safe.substringAfterLast('.', "bin")); n++ }
        f.writeBytes(bytes)
        return Saved(f.absolutePath, Uri.parse("content://$packageName.files/dl/" + Uri.encode(f.name)), f.name)
    }

    private fun writePdf(id: String, name: String, paper: String, wv: WebView) {
        val tmp = File(cacheDir, "biodata-$id.pdf")
        val finish: (String?) -> Unit = { err ->
            Thread {
                try {
                    if (err != null) throw IllegalStateException(err)
                    val bytes = tmp.readBytes()
                    val s = store(name, "application/pdf", bytes)
                    toast("Saved: ${s.where}")
                    notifySaved(s, "application/pdf")
                    pdfJobs[id] = "ok:${s.where}|${s.uri ?: ""}"
                } catch (e: Exception) {
                    pdfJobs[id] = "error:${e.message}"
                } finally {
                    tmp.delete()
                    runOnUiThread { try { wv.destroy() } catch (_: Exception) { }; printView = null }
                }
            }.start()
        }
        try {
            val cls = Class.forName("android.print.PdfWriter")
            val inst = cls.getField("INSTANCE").get(null)
            val m = cls.getMethod("write", WebView::class.java, String::class.java, String::class.java, File::class.java, Function1::class.java)
            m.invoke(inst, wv, name, paper, tmp, finish)
        } catch (e: Throwable) {
            pdfJobs[id] = "error:nohelper"
            try { wv.destroy() } catch (_: Exception) { }
            printView = null
        }
    }

    // ───────────── notifications ─────────────

    private val channelId = "saved_files"

    /** Asks (once) for the notification permission that Android 13+ requires. */
    private fun askNotifyPermission() {
        if (Build.VERSION.SDK_INT < 33) return
        if (checkSelfPermission("android.permission.POST_NOTIFICATIONS") == PackageManager.PERMISSION_GRANTED) return
        val p = Updater.prefs(this)
        if (p.getBoolean("asked_notify", false)) return
        p.edit().putBoolean("asked_notify", true).apply()
        runOnUiThread { requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 41) }
    }

    /** "Saved" notification: shows where the file went; tap opens it, "Share" sends it on. */
    private fun notifySaved(s: Saved, mime: String) {
        askNotifyPermission()
        try {
            if (Build.VERSION.SDK_INT >= 33 &&
                checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) return
            val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                nm.createNotificationChannel(
                    NotificationChannel(channelId, "Saved files", NotificationManager.IMPORTANCE_DEFAULT)
                        .apply { description = "Tells you where a PDF, picture or backup was saved" }
                )
            }
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            val code = (System.currentTimeMillis() % 100000).toInt()
            val view = if (s.uri != null)
                Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(s.uri, mime)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                }
            else Intent(DownloadManager.ACTION_VIEW_DOWNLOADS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            val b = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) Notification.Builder(this, channelId) else Notification.Builder(this)
            b.setSmallIcon(android.R.drawable.stat_sys_download_done)
                .setContentTitle(s.name + " saved")
                .setContentText(s.where)
                .setStyle(Notification.BigTextStyle().bigText("Saved to " + s.where + "\nTap to open"))
                .setContentIntent(PendingIntent.getActivity(this, code, view, flags))
                .setAutoCancel(true)
            if (s.uri != null) {
                val send = Intent(Intent.ACTION_SEND).apply {
                    type = mime
                    putExtra(Intent.EXTRA_STREAM, s.uri)
                    clipData = ClipData.newRawUri(s.name, s.uri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                val chooser = Intent.createChooser(send, "Share " + s.name).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                b.addAction(
                    Notification.Action.Builder(
                        Icon.createWithResource(this, android.R.drawable.ic_menu_share), "Share",
                        PendingIntent.getActivity(this, code + 1, chooser, flags)
                    ).build()
                )
            }
            nm.notify(code, b.build())
        } catch (_: Exception) { }
    }
}

/** Gives other apps (WhatsApp, Telegram…) read access to a saved file on Android 7–9. */
class FileShareProvider : ContentProvider() {
    private fun file(uri: Uri): File? {
        val ctx = context ?: return null
        val name = uri.lastPathSegment ?: return null
        if (name.contains("/") || name.contains("..")) return null
        val f = File(ctx.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: ctx.filesDir, name)
        return if (f.isFile) f else null
    }

    override fun onCreate(): Boolean = true

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        val f = file(uri) ?: throw java.io.FileNotFoundException(uri.toString())
        return ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun getType(uri: Uri): String? {
        val n = (uri.lastPathSegment ?: "").lowercase()
        return when {
            n.endsWith(".pdf") -> "application/pdf"
            n.endsWith(".png") -> "image/png"
            n.endsWith(".html") -> "text/html"
            n.endsWith(".txt") -> "text/plain"
            n.endsWith(".json") -> "application/json"
            else -> "application/octet-stream"
        }
    }

    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, selectionArgs: Array<out String>?, sortOrder: String?): Cursor? {
        val f = file(uri) ?: return null
        val cols: Array<String> = projection?.map { it }?.toTypedArray() ?: arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
        val c = MatrixCursor(cols)
        c.addRow(Array<Any?>(cols.size) { i -> if (cols[i] == OpenableColumns.SIZE) f.length() else f.name })
        return c
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Fires about once a day (while automatic updates are on) to look for a newer release. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val pending = goAsync()
        Thread {
            try { Updater.checkAndDownload(context.applicationContext) } catch (_: Exception) { } finally { pending.finish() }
        }.start()
    }
}

/** Update logic shared by the JavaScript bridge and the background receiver. */
object Updater {
    private const val REPO = "singhmahadev2024-spec/vivah-biodata"
    private const val APK_NAME = "Vivah-Biodata.apk"
    private const val FILE = "Vivah-Biodata-update.apk"

    fun prefs(c: Context) = c.getSharedPreferences("vivah_update", Context.MODE_PRIVATE)

    fun currentVersion(c: Context): String =
        try { c.packageManager.getPackageInfo(c.packageName, 0).versionName ?: "0" } catch (e: Exception) { "0" }

    /** "vv0.5.1" -> [0,5,1] */
    fun parts(v: String): List<Int> =
        Regex("\\d+").findAll(v.trimStart { !it.isDigit() }).map { it.value.toInt() }.take(4).toList()

    fun isNewer(latest: String, current: String): Boolean {
        val a = parts(latest); val b = parts(current)
        for (i in 0 until maxOf(a.size, b.size)) {
            val x = a.getOrElse(i) { 0 }; val y = b.getOrElse(i) { 0 }
            if (x != y) return x > y
        }
        return false
    }

    fun schedule(c: Context, on: Boolean) {
        val am = c.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val pi = PendingIntent.getBroadcast(c, 7, Intent(c, UpdateReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        am.cancel(pi)
        if (on) am.setInexactRepeating(AlarmManager.RTC, System.currentTimeMillis() + 60 * 60 * 1000L, AlarmManager.INTERVAL_DAY, pi)
    }

    private fun onWifi(c: Context): Boolean {
        val cm = c.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
        val caps = cm.getNetworkCapabilities(cm.activeNetwork) ?: return false
        return caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) || caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)
    }

    /** Background path: check GitHub, download the APK if newer (respecting "Wi-Fi only"). */
    fun checkAndDownload(c: Context) {
        val p = prefs(c)
        if (!p.getBoolean("auto", false)) return
        val wifiOnly = p.getBoolean("wifi_only", true)
        if (wifiOnly && !onWifi(c)) return
        val conn = URL("https://api.github.com/repos/$REPO/releases/latest").openConnection() as HttpURLConnection
        conn.connectTimeout = 10000; conn.readTimeout = 10000
        conn.setRequestProperty("Accept", "application/vnd.github+json")
        val json = JSONObject(conn.inputStream.bufferedReader().use { it.readText() })
        val tag = json.optString("tag_name")
        if (!isNewer(tag, currentVersion(c))) return
        if (p.getString("downloaded_tag", "") == tag) return
        val assets = json.optJSONArray("assets") ?: return
        for (i in 0 until assets.length()) {
            val a = assets.getJSONObject(i)
            if (a.optString("name") == APK_NAME) {
                enqueue(c, a.getString("browser_download_url"), wifiOnly)
                p.edit().putString("downloaded_tag", tag).apply()
                return
            }
        }
    }

    fun enqueue(c: Context, url: String, wifiOnly: Boolean) {
        require(url.startsWith("https://github.com/$REPO/")) { "unexpected update address" }
        val dm = c.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
        File(c.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS), FILE).delete()
        val req = DownloadManager.Request(Uri.parse(url))
            .setTitle("Vivah Biodata update")
            .setDescription("Tap when finished to install")
            .setMimeType("application/vnd.android.package-archive")
            .setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED)
            .setDestinationInExternalFilesDir(c, Environment.DIRECTORY_DOWNLOADS, FILE)
            .setAllowedOverMetered(!wifiOnly)
            .setAllowedOverRoaming(false)
        prefs(c).edit().putLong("download_id", dm.enqueue(req)).apply()
    }

    fun status(c: Context): String {
        val id = prefs(c).getLong("download_id", -1)
        if (id < 0) return "idle"
        val dm = c.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
        dm.query(DownloadManager.Query().setFilterById(id)).use { cur ->
            if (!cur.moveToFirst()) return "idle"
            val st = cur.getInt(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS))
            return when (st) {
                DownloadManager.STATUS_SUCCESSFUL -> "ready"
                DownloadManager.STATUS_FAILED -> "failed"
                else -> {
                    val done = cur.getLong(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR))
                    val total = cur.getLong(cur.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES))
                    "downloading:" + (if (total > 0) (done * 100 / total).toInt() else 0)
                }
            }
        }
    }

    fun install(a: android.app.Activity): String {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !a.packageManager.canRequestPackageInstalls()) {
            a.runOnUiThread {
                a.startActivity(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + a.packageName)))
            }
            return "needs_permission"
        }
        val id = prefs(a).getLong("download_id", -1)
        if (id < 0) return "error:nothing downloaded"
        val dm = a.getSystemService(Context.DOWNLOAD_SERVICE) as DownloadManager
        val uri = dm.getUriForDownloadedFile(id) ?: return "error:file missing"
        a.runOnUiThread {
            a.startActivity(Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            })
        }
        return "ok"
    }
}


/** Optional lock: the app asks for the phone's own fingerprint / PIN / pattern. */
object AppLock {
    private fun p(c: Context) = c.getSharedPreferences("vivah_lock", Context.MODE_PRIVATE)
    fun enabled(c: Context): Boolean = p(c).getBoolean("on", false) && secure(c)
    fun set(c: Context, on: Boolean) { p(c).edit().putBoolean("on", on).apply() }
    fun secure(c: Context): Boolean = try {
        val km = c.getSystemService(Context.KEYGUARD_SERVICE) as KeyguardManager
        if (Build.VERSION.SDK_INT >= 23) km.isDeviceSecure else km.isKeyguardSecure
    } catch (_: Exception) { false }
}

/** Optional daily reminder notification ("finish your biodata"). */
object Reminder {
    private fun p(c: Context) = c.getSharedPreferences("vivah_reminder", Context.MODE_PRIVATE)
    fun hour(c: Context): Int = p(c).getInt("hour", 20)
    fun on(c: Context): Boolean = p(c).getBoolean("on", false)

    fun set(c: Context, on: Boolean, hour: Int) {
        p(c).edit().putBoolean("on", on).putInt("hour", hour.coerceIn(0, 23)).apply()
        arm(c)
    }

    /** (Re)arms or cancels the daily alarm from the saved settings. */
    fun arm(c: Context) {
        val am = c.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val pi = PendingIntent.getBroadcast(c, 9, Intent(c, ReminderReceiver::class.java), PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        am.cancel(pi)
        if (!on(c)) return
        val cal = java.util.Calendar.getInstance().apply {
            set(java.util.Calendar.HOUR_OF_DAY, hour(c)); set(java.util.Calendar.MINUTE, 0); set(java.util.Calendar.SECOND, 0)
            if (timeInMillis <= System.currentTimeMillis()) add(java.util.Calendar.DAY_OF_YEAR, 1)
        }
        am.setInexactRepeating(AlarmManager.RTC, cal.timeInMillis, AlarmManager.INTERVAL_DAY, pi)
    }
}

/** Posts the daily reminder. */
class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        try {
            if (!Reminder.on(context)) return
            if (Build.VERSION.SDK_INT >= 33 &&
                context.checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) return
            val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                nm.createNotificationChannel(
                    NotificationChannel("reminders", "Daily reminder", NotificationManager.IMPORTANCE_DEFAULT)
                        .apply { description = "A gentle nudge to finish or update your biodata" }
                )
            }
            val open = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            val pi = PendingIntent.getActivity(context, 10, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
            val b = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) Notification.Builder(context, "reminders") else Notification.Builder(context)
            b.setSmallIcon(android.R.drawable.ic_menu_edit)
                .setContentTitle("Your biodata is waiting")
                .setContentText("Finish or update it – it takes a few minutes.")
                .setContentIntent(pi)
                .setAutoCancel(true)
            nm.notify(9100, b.build())
        } catch (_: Exception) { }
    }
}

/** Alarms are forgotten when the phone restarts, so the reminder is armed again. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED) {
            try { Reminder.arm(context) } catch (_: Exception) { }
        }
    }
}
