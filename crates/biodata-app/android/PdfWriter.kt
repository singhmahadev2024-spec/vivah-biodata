// Lives in the *android.print* package on purpose: the callbacks that Android's print framework needs
// (LayoutResultCallback / WriteResultCallback) can only be created from inside that package. This is
// the well-known way to turn a WebView into a real (vector, text-selectable) PDF file without
// showing any print dialog. CI copies this file next to MainActivity.kt; MainActivity finds it by
// reflection, so the app still works (falling back to the print dialog) if it is ever missing.
package android.print

import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.webkit.WebView
import java.io.File

object PdfWriter {
    /** Writes the page shown by [wv] to [out]. [done] gets null on success or an error text. */
    @JvmStatic
    fun write(wv: WebView, job: String, paper: String, out: File, done: (String?) -> Unit) {
        try {
            val adapter = wv.createPrintDocumentAdapter(job)
            val size = if (paper == "letter") PrintAttributes.MediaSize.NA_LETTER else PrintAttributes.MediaSize.ISO_A4
            val attrs = PrintAttributes.Builder()
                .setMediaSize(size)
                .setResolution(PrintAttributes.Resolution("pdf", "pdf", 600, 600))
                .setMinMargins(PrintAttributes.Margins.NO_MARGINS)
                .build()
            adapter.onLayout(null, attrs, CancellationSignal(), object : PrintDocumentAdapter.LayoutResultCallback() {
                override fun onLayoutFinished(info: PrintDocumentInfo, changed: Boolean) {
                    try {
                        val fd = ParcelFileDescriptor.open(
                            out,
                            ParcelFileDescriptor.MODE_READ_WRITE or ParcelFileDescriptor.MODE_CREATE or ParcelFileDescriptor.MODE_TRUNCATE
                        )
                        adapter.onWrite(arrayOf(PageRange.ALL_PAGES), fd, CancellationSignal(), object : PrintDocumentAdapter.WriteResultCallback() {
                            override fun onWriteFinished(pages: Array<PageRange>) {
                                try { fd.close() } catch (_: Exception) { }
                                adapter.onFinish()
                                done(null)
                            }

                            override fun onWriteFailed(error: CharSequence?) {
                                try { fd.close() } catch (_: Exception) { }
                                done(error?.toString() ?: "could not write the PDF")
                            }
                        })
                    } catch (e: Exception) {
                        done(e.message ?: "could not write the PDF")
                    }
                }

                override fun onLayoutFailed(error: CharSequence?) {
                    done(error?.toString() ?: "could not lay out the page")
                }
            }, Bundle())
        } catch (e: Exception) {
            done(e.message ?: "could not start the PDF")
        }
    }
}
