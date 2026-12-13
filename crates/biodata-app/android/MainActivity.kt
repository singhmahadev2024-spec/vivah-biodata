package dev.dioxus.main

import android.app.AlarmManager
import android.app.DownloadManager
import android.app.PendingIntent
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

    override fun onWebViewCreate(webView: WebView) {
        Updater.schedule(this, Updater.prefs(this).getBoolean("auto", false))
        webView.addJavascriptInterface(NativeBridge(), "AndroidNative")
    }

    private fun toast(msg: String) = runOnUiThread { Toast.makeText(this, msg, Toast.LENGTH_LONG).show() }

    inner class NativeBridge {
        @JavascriptInterface
        fun available(): Boolean = true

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
            if (uri.scheme !in listOf("https", "http", "mailto")) return false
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

        private fun save(name: String, mime: String, bytes: ByteArray): String {
            val safe = name.replace(Regex("[^A-Za-z0-9._-]"), "_")
            return try {
                val where: String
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
                    where = "Downloads/Vivah Biodata/$safe"
                } else {
                    val dir = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: filesDir
                    val f = File(dir, safe)
                    f.writeBytes(bytes)
                    where = f.absolutePath
                }
                toast("Saved: $where")
                "ok:$where"
            } catch (e: Exception) {
                toast("Couldn't save: ${e.message}")
                "error:${e.message}"
            }
        }
    }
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
