package dev.dioxus.main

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
import java.io.File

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
